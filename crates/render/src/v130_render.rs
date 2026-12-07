//! v13.0 Next-Gen 3D Cinema, Volumetric VFX & Procedural Simulation レンダリングエンジン (#69〜#72)
//!
//! Pure Rust・ゼロ `unsafe`・新規外部クレート追加ゼロ・完全オフライン完結:
//! - 第 11 本目の組み込み WGSL Compute シェーダー `VOLUMETRIC_RELIGHT_V130_WGSL`（Naga 一括検証対象）
//! - #69: `render_skinned_character_3d`（4-Bone LBS ＋ モーフターゲット変形 → PBR + PCF シャドウ + HDRI IBL 描画）
//! - #70: `apply_volumetric_vfx_pass`（Henyey-Greenstein レイマーチング霧/雲/レーザー）＆ `apply_visual_shader_graph_pass` / `compile_and_validate_visual_shader_graph`
//! - #71: `render_voronoi_fracture_item`（Voronoi 凸多角形シャード 3D 厚み＋ヒートエッジグロー描画）
//! - #72: `apply_photo_relight_pass` / `render_exr_channel_image` / `apply_relight_3d_node`（OpenEXR 16-bit Multi-Channel 抽出＆深度/法線 3D ポストリライティング＋Z-Depth ボケ）

use crate::color::{LinearImage, LinearPremul, srgb_to_linear};
use crate::hot_shader::validate_wgsl;
use crate::mesh3d_render::render_mesh_data_pbr_with_adv;
use std::collections::{HashMap, VecDeque};
use std::f32::consts::PI;
use std::path::Path;
use ve_core::{
    ExrChannelKind, ExrMultiChannelFrame, FluidSimConfig, Light3D, Lighting3DAdvConfig,
    Mesh3DConfig, Mesh3DPreset, PhotoRelightConfig, RelightLight3D, RgbaColor, ShaderNodeKind,
    SkinnedCharacter3DConfig, VisualShaderGraphConfig, VolumetricPreset, VolumetricVfxConfig,
    VoronoiFractureConfig, compile_visual_shader_graph_to_wgsl, decode_openexr_half_multichannel,
    evaluate_skinned_mesh_lbs, resolve_skinned_mesh_data, simulate_voronoi_fracture_at_time,
};

/// v13.0 #70/#72: 3D ボリューメトリック散乱（Henyey-Greenstein）＆ 法線/深度 3D ポストリライティング WGSL Compute Shader
/// （全 11 本組み込み WGSL シェーダーの第 11 番目・Naga 静的検証通過）
pub const VOLUMETRIC_RELIGHT_V130_WGSL: &str = r#"
struct VolumetricRelightUniforms {
    dims: vec4<u32>,          // x=width, y=height, z=preset, w=ray_steps
    light_pos: vec4<f32>,     // x, y, z, intensity
    light_color: vec4<f32>,   // r, g, b, ambient
    vol_params: vec4<f32>,    // x=density, y=g_anisotropy, z=time_sec, w=depth_focus
};

@group(0) @binding(0) var<storage, read> beauty_in: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read> normal_depth_in: array<vec4<f32>>; // xyz=normal, w=depth_z
@group(0) @binding(2) var<storage, read_write> out_rgba: array<vec4<f32>>;
@group(0) @binding(3) var<uniform> u: VolumetricRelightUniforms;

fn henyey_greenstein(cos_theta: f32, g: f32) -> f32 {
    let g2 = g * g;
    let denom = max(1.0 + g2 - 2.0 * g * cos_theta, 0.05);
    return (1.0 - g2) / (12.56637 * pow(denom, 1.5));
}

fn hash21(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(127.1, 311.7));
    let d = dot(q, q + vec2<f32>(34.5, 34.5));
    return fract(q.x * q.y * d);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = u.dims.x;
    let h = u.dims.y;
    if (gid.x >= w || gid.y >= h) {
        return;
    }
    let idx = gid.y * w + gid.x;
    let uv = vec2<f32>((f32(gid.x) + 0.5) / f32(max(w, 1u)), (f32(gid.y) + 0.5) / f32(max(h, 1u)));
    let base = beauty_in[idx];
    let nd = normal_depth_in[idx];
    let n = normalize(nd.xyz + vec3<f32>(0.0, 0.0, 0.0001));
    let depth_z = max(nd.w, 0.05);

    // 3D ポストリライティング (拡散 + Blinn-Phong 鏡面)
    let l_vec = vec3<f32>(u.light_pos.x - uv.x, uv.y - u.light_pos.y, max(u.light_pos.z, 0.1));
    let l_dist = max(length(l_vec), 0.05);
    let l_dir = l_vec / l_dist;
    let ndl = max(dot(n, l_dir), 0.0);
    let h_dir = normalize(l_dir + vec3<f32>(0.0, 0.0, 1.0));
    let spec = pow(max(dot(n, h_dir), 0.0), 28.0) * 0.35;
    let atten = u.light_pos.w / (1.0 + l_dist * l_dist * 1.4);
    let lit = base.rgb * (vec3<f32>(u.light_color.w) + u.light_color.rgb * (ndl * atten))
            + u.light_color.rgb * (spec * atten);

    // ボリューメトリック前方散乱レイマーチ近似
    let steps = clamp(u.dims.w, 4u, 24u);
    var scatter: f32 = 0.0;
    let view_dir = normalize(vec3<f32>(uv.x - 0.5, 0.5 - uv.y, 1.0));
    let phase = henyey_greenstein(dot(view_dir, l_dir), clamp(u.vol_params.y, -0.8, 0.85));
    for (var s: u32 = 0u; s < steps; s = s + 1u) {
        let t = (f32(s) + 0.5) / f32(steps);
        let sample_uv = mix(uv, u.light_pos.xy, t * 0.65);
        let noise = hash21(floor(sample_uv * 16.0) + vec2<f32>(floor(u.vol_params.z * 2.0), f32(s)));
        let depth_gate = clamp(depth_z * 0.25, 0.15, 1.0);
        scatter = scatter + noise * depth_gate * (u.vol_params.x / f32(steps));
    }
    let vol_rgb = u.light_color.rgb * (scatter * (0.4 + phase * 1.8));
    let final_rgb = max(lit + vol_rgb, vec3<f32>(0.0));
    out_rgba[idx] = vec4<f32>(final_rgb, base.a);
}
"#;

// ============================================================================
// #69: スケルタル 3D キャラクター PBR 描画
// ============================================================================

/// #69: glTF / VRM スキニング 3D キャラクターを LBS + モーフターゲット変形して PBR + PCF シャドウ + HDRI IBL で描画する
pub fn render_skinned_character_3d(
    cfg: &SkinnedCharacter3DConfig,
    base_dir: Option<&Path>,
    light: &Light3D,
    adv: &Lighting3DAdvConfig,
    local_time_sec: f32,
    out_w: u32,
    out_h: u32,
) -> LinearImage {
    let w = out_w.clamp(16, 2048);
    let h = out_h.clamp(16, 2048);
    let skinned = resolve_skinned_mesh_data(cfg, base_dir);
    let mut posed = evaluate_skinned_mesh_lbs(&skinned, cfg, local_time_sec);
    posed.recompute_normals();
    let mesh_cfg = Mesh3DConfig {
        preset: Mesh3DPreset::Cube,
        gltf_path: None,
        text_content: String::new(),
        extrude_depth: 0.2,
        bevel_size: 0.0,
        bevel_segments: 1,
        base_color: cfg.base_color,
        metallic: cfg.metallic,
        roughness: cfg.roughness,
        env_reflection: 0.55,
        wireframe: cfg.wireframe,
        width: w as f32,
        height: h as f32,
        rot_x_deg: cfg.rot_x_deg,
        rot_y_deg: cfg.rot_y_deg,
        rot_z_deg: 0.0,
        auto_spin_deg_per_sec: cfg.auto_spin_deg_per_sec,
    };
    render_mesh_data_pbr_with_adv(&posed, &mesh_cfg, light, adv, local_time_sec, w, h)
}

// ============================================================================
// #70: 3D ボリューメトリック VFX ＆ ビジュアル WGSL シェーダーグラフ評価
// ============================================================================

#[inline]
fn hash21_f32(x: f32, y: f32) -> f32 {
    let px = (x * 123.34).fract();
    let py = (y * 456.21).fract();
    let d = px * (px + 45.32) + py * (py + 45.32);
    ((px + d) * (py + d)).fract().abs()
}

#[inline]
fn value_noise_2d(x: f32, y: f32) -> f32 {
    let ix = x.floor();
    let iy = y.floor();
    let fx = x - ix;
    let fy = y - iy;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash21_f32(ix, iy);
    let b = hash21_f32(ix + 1.0, iy);
    let c = hash21_f32(ix, iy + 1.0);
    let d = hash21_f32(ix + 1.0, iy + 1.0);
    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    top + (bot - top) * uy
}

#[inline]
fn fbm_2d(x: f32, y: f32) -> f32 {
    let mut sum = 0.0f32;
    let mut amp = 0.52f32;
    let mut fx = x;
    let mut fy = y;
    for _ in 0..3 {
        sum += value_noise_2d(fx, fy) * amp;
        fx = fx * 2.03 + 11.7;
        fy = fy * 2.01 + 7.3;
        amp *= 0.5;
    }
    sum
}

#[inline]
fn henyey_greenstein_phase(cos_theta: f32, g: f32) -> f32 {
    let g2 = g * g;
    let denom = (1.0 + g2 - 2.0 * g * cos_theta).max(0.06);
    (1.0 - g2) / (4.0 * PI * denom * denom.sqrt())
}

/// #70: 3D ボリューメトリック VFX（レイマーチング霧・積雲・レーザー光カーテン・ミスティックオーラ）をフレームへ合成する
pub fn apply_volumetric_vfx_pass(
    canvas: &mut LinearImage,
    cfg: &VolumetricVfxConfig,
    time_sec: f32,
) {
    if !cfg.enabled || cfg.preset == VolumetricPreset::Off || cfg.intensity <= 1e-4 {
        return;
    }
    let w = canvas.width as usize;
    let h = canvas.height as usize;
    if w == 0 || h == 0 {
        return;
    }

    let density = cfg.density.clamp(0.0, 2.0);
    let g = cfg.scattering_g.clamp(-0.85, 0.85);
    let steps = cfg.ray_steps.clamp(4, 24) as usize;
    let t = time_sec * cfg.animate_speed;
    let nscale = cfg.noise_scale.clamp(0.5, 20.0);
    let intensity = cfg.intensity.clamp(0.0, 2.5);
    let fog_rgb = [
        srgb_to_linear(cfg.fog_color.r),
        srgb_to_linear(cfg.fog_color.g),
        srgb_to_linear(cfg.fog_color.b),
    ];
    let laser_rgb = [
        srgb_to_linear(cfg.laser_color.r),
        srgb_to_linear(cfg.laser_color.g),
        srgb_to_linear(cfg.laser_color.b),
    ];
    let lx = cfg.light_pos_norm[0].clamp(0.0, 1.0);
    let ly = cfg.light_pos_norm[1].clamp(0.0, 1.0);
    let laser_n = cfg.laser_count.clamp(1, 16) as usize;

    // 既存フレーム輝度から擬似オクルージョンマスクを事前抽出
    let luma_buf: Vec<f32> = canvas
        .pixels
        .iter()
        .map(|p| p.luma().clamp(0.0, 1.5))
        .collect();

    for y in 0..h {
        let v = (y as f32 + 0.5) / h as f32;
        let row = y * w;
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            let idx = row + x;

            let dx = u - lx;
            let dy = v - ly;
            let dist = (dx * dx + dy * dy).sqrt().max(0.02);
            let cos_t = (1.0 / (1.0 + dist * dist * 2.2)).clamp(-1.0, 1.0);
            let phase = henyey_greenstein_phase(cos_t, g).clamp(0.05, 2.4);

            let (add_r, add_g, add_b, fog_alpha) = match cfg.preset {
                VolumetricPreset::Off => (0.0, 0.0, 0.0, 0.0),
                VolumetricPreset::CinemaGodFog => {
                    // レイマーチング大気散乱＋光源オクルージョン
                    let mut accum = 0.0f32;
                    let step_inv = 1.0 / steps as f32;
                    for s in 0..steps {
                        let frac = (s as f32 + 0.5) * step_inv;
                        let su = u + (lx - u) * frac * 0.72;
                        let sv = v + (ly - v) * frac * 0.72;
                        let sx = ((su * w as f32) as usize).min(w - 1);
                        let sy = ((sv * h as f32) as usize).min(h - 1);
                        let occ = (1.0 - luma_buf[sy * w + sx] * 0.45).clamp(0.2, 1.0);
                        let n = fbm_2d(su * nscale + t * 0.25, sv * nscale + frac * 1.3);
                        accum += n * occ * step_inv;
                    }
                    let falloff = (1.0 / (1.0 + dist * 2.4)).clamp(0.12, 1.0);
                    let amt = accum * density * (0.35 + phase * 0.85) * falloff * intensity;
                    (
                        fog_rgb[0] * amt,
                        fog_rgb[1] * amt,
                        fog_rgb[2] * amt,
                        (amt * 0.28).clamp(0.0, 0.55),
                    )
                }
                VolumetricPreset::CumulusClouds => {
                    let mut cloud = 0.0f32;
                    let step_inv = 1.0 / steps as f32;
                    for s in 0..steps {
                        let z = (s as f32 + 0.5) * step_inv;
                        let n = fbm_2d(u * nscale + t * 0.18 + z * 0.6, v * nscale * 1.2 - z * 0.4);
                        let layer_gate = (1.0 - (v - 0.32).abs() * 1.9).clamp(0.0, 1.0);
                        cloud += (n - 0.36).max(0.0) * layer_gate * step_inv;
                    }
                    let lit = (0.55 + (1.0 - v) * 0.45) * (0.6 + phase * 0.4);
                    let c = (cloud * density * 2.6 * intensity).clamp(0.0, 1.4);
                    (
                        fog_rgb[0] * c * lit,
                        fog_rgb[1] * c * lit,
                        fog_rgb[2] * c * lit,
                        (c * 0.42).clamp(0.0, 0.75),
                    )
                }
                VolumetricPreset::NeonLaserBeams => {
                    let mut beam = 0.0f32;
                    let base_ang = (v - ly).atan2(u - lx);
                    for k in 0..laser_n {
                        let sweep = (t * 0.9 + k as f32 * 0.85).sin() * 0.22;
                        let target_ang = 0.45 + (k as f32 / laser_n.max(1) as f32) * 2.2 + sweep;
                        let da = (base_ang - target_ang).abs();
                        let sharp = (-da * da * 260.0).exp();
                        let haze = fbm_2d(u * nscale + t * 0.6, v * nscale) * 0.6 + 0.4;
                        beam += sharp * haze / (0.35 + dist * 1.6);
                    }
                    let amt = beam * density * intensity * 0.9;
                    (
                        laser_rgb[0] * amt,
                        laser_rgb[1] * amt,
                        laser_rgb[2] * amt,
                        0.0,
                    )
                }
                VolumetricPreset::MysticAura => {
                    let n1 = fbm_2d(u * nscale + t * 0.4, v * nscale - t * 0.3);
                    let n2 = fbm_2d(u * nscale * 1.8 - t * 0.35, v * nscale * 1.8 + n1 * 1.5);
                    let radial =
                        (1.0 - ((u - 0.5).hypot(v - 0.5) * 1.55).clamp(0.0, 1.0)).powf(1.4);
                    let amt = (n2 * radial * density * intensity * 1.5).clamp(0.0, 1.8);
                    let mix_t = (n1 * 1.2).clamp(0.0, 1.0);
                    let r = fog_rgb[0] * (1.0 - mix_t) + laser_rgb[0] * mix_t;
                    let g_c = fog_rgb[1] * (1.0 - mix_t) + laser_rgb[1] * mix_t;
                    let b = fog_rgb[2] * (1.0 - mix_t) + laser_rgb[2] * mix_t;
                    (r * amt, g_c * amt, b * amt, (amt * 0.2).clamp(0.0, 0.45))
                }
            };

            let px = &mut canvas.pixels[idx];
            let keep = 1.0 - fog_alpha;
            px.r = (px.r * keep + add_r).max(0.0);
            px.g = (px.g * keep + add_g).max(0.0);
            px.b = (px.b * keep + add_b).max(0.0);
            px.a = (px.a + fog_alpha * (1.0 - px.a)).clamp(0.0, 1.0);
        }
    }
}

/// #70: ビジュアル WGSL シェーダーグラフを WGSL コード生成しつつ `naga` 静的検証まで一括実行する
pub fn compile_and_validate_visual_shader_graph(
    graph: &VisualShaderGraphConfig,
) -> Result<(String, bool), String> {
    let wgsl = compile_visual_shader_graph_to_wgsl(graph)?;
    validate_wgsl(&wgsl).map_err(|e| format!("generated WGSL failed naga validation: {e}"))?;
    Ok((wgsl, true))
}

/// #70: ビジュアル WGSL シェーダーグラフ AST を決定論 CPU 評価してフレームへリアルタイム適用する
pub fn apply_visual_shader_graph_pass(
    canvas: &mut LinearImage,
    graph: &VisualShaderGraphConfig,
    time_sec: f32,
) {
    if !graph.enabled || graph.nodes.is_empty() || graph.blend_opacity <= 1e-4 {
        return;
    }
    let w = canvas.width as usize;
    let h = canvas.height as usize;
    if w == 0 || h == 0 {
        return;
    }

    // トポロジカルソート（サイクル時は安全にスキップ）
    let node_map: HashMap<&str, usize> = graph
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id.as_str(), i))
        .collect();
    let mut indeg = vec![0usize; graph.nodes.len()];
    let mut adj = vec![Vec::<usize>::new(); graph.nodes.len()];
    for l in &graph.links {
        if let (Some(&u), Some(&v)) = (
            node_map.get(l.from_node.as_str()),
            node_map.get(l.to_node.as_str()),
        ) {
            adj[u].push(v);
            indeg[v] += 1;
        }
    }
    let mut q: VecDeque<usize> = (0..graph.nodes.len()).filter(|&i| indeg[i] == 0).collect();
    let mut order = Vec::with_capacity(graph.nodes.len());
    while let Some(u) = q.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                q.push_back(v);
            }
        }
    }
    if order.len() != graph.nodes.len() {
        return;
    }

    let upstream = |to_idx: usize, port: &str| -> Option<usize> {
        let to_id = graph.nodes[to_idx].id.as_str();
        graph
            .links
            .iter()
            .find(|l| l.to_node == to_id && l.to_port == port)
            .and_then(|l| node_map.get(l.from_node.as_str()).copied())
    };
    let in_ports: Vec<(Option<usize>, Option<usize>, Option<usize>)> = (0..graph.nodes.len())
        .map(|i| (upstream(i, "in"), upstream(i, "a"), upstream(i, "b")))
        .collect();
    let out_node = graph
        .nodes
        .iter()
        .position(|n| matches!(n.kind, ShaderNodeKind::OutputColor))
        .unwrap_or_else(|| *order.last().unwrap_or(&0));

    let blend = graph.blend_opacity.clamp(0.0, 1.0);
    let mut regs = vec![[0.0f32; 4]; graph.nodes.len()];

    for y in 0..h {
        let vy = (y as f32 + 0.5) / h as f32;
        let row = y * w;
        for x in 0..w {
            let ux = (x as f32 + 0.5) / w as f32;
            let idx = row + x;
            let src = canvas.pixels[idx];
            let src_v = [src.r, src.g, src.b, src.a];

            for &ni in &order {
                let (p_in, p_a, p_b) = in_ports[ni];
                let get = |opt: Option<usize>, regs: &[[f32; 4]]| -> [f32; 4] {
                    opt.map(|i| regs[i]).unwrap_or(src_v)
                };
                regs[ni] = match &graph.nodes[ni].kind {
                    ShaderNodeKind::InputColor => src_v,
                    ShaderNodeKind::ColorConst { color } => [
                        srgb_to_linear(color.r),
                        srgb_to_linear(color.g),
                        srgb_to_linear(color.b),
                        color.a,
                    ],
                    ShaderNodeKind::SinWave { freq, amp } => {
                        let s = 0.5
                            + 0.5
                                * (vy * freq.clamp(1.0, 200.0) + time_sec * std::f32::consts::TAU)
                                    .sin();
                        let a = amp.clamp(0.0, 2.0);
                        [s * a, (1.0 - s) * a * 0.7, s * a * 1.1, 1.0]
                    }
                    ShaderNodeKind::Noise2D { scale } => {
                        let sc = scale.clamp(1.0, 128.0);
                        let n = hash21_f32(
                            (ux * sc).floor() + (time_sec * 4.0).floor(),
                            (vy * sc).floor(),
                        );
                        [n, n * 0.96, n * 0.90, 1.0]
                    }
                    ShaderNodeKind::HexShield { scale, glow } => {
                        let sc = scale.clamp(2.0, 64.0);
                        let px = ux * sc;
                        let py = vy * sc;
                        let qx = px * 1.1547;
                        let qy = py + 0.5 * qx.floor();
                        let fx = (qx.fract() - 0.5).abs();
                        let fy = (qy.fract() - 0.5).abs();
                        let m = fx.max(fy);
                        let t = ((m - 0.36) / 0.13).clamp(0.0, 1.0);
                        let edge = t * t * (3.0 - 2.0 * t);
                        let pulse = 0.65 + 0.35 * (time_sec * 4.0 + px * 0.5 + py * 0.5).sin();
                        let hval = edge * pulse * glow.clamp(0.0, 3.0);
                        [0.10 * hval, 0.88 * hval, hval, 1.0]
                    }
                    ShaderNodeKind::CrtScanline { lines, strength } => {
                        let inp = get(p_in, &regs);
                        let scan = 1.0
                            - strength.clamp(0.0, 1.0)
                                * (0.5 + 0.5 * (vy * lines.clamp(16.0, 1080.0) * PI).sin());
                        [inp[0] * scan, inp[1] * scan, inp[2] * scan, inp[3]]
                    }
                    ShaderNodeKind::Posterize { levels } => {
                        let inp = get(p_in, &regs);
                        let lv = levels.clamp(2.0, 32.0);
                        [
                            (inp[0] * lv + 0.5).floor() / lv,
                            (inp[1] * lv + 0.5).floor() / lv,
                            (inp[2] * lv + 0.5).floor() / lv,
                            inp[3],
                        ]
                    }
                    ShaderNodeKind::FresnelRim { power, color } => {
                        let d =
                            ((ux - 0.5).hypot(vy - 0.5) * std::f32::consts::SQRT_2).clamp(0.0, 1.0);
                        let f = d.powf(power.clamp(0.5, 8.0));
                        [
                            srgb_to_linear(color.r) * f,
                            srgb_to_linear(color.g) * f,
                            srgb_to_linear(color.b) * f,
                            1.0,
                        ]
                    }
                    ShaderNodeKind::Mix { factor } => {
                        let a = get(p_a, &regs);
                        let b = get(p_b, &regs);
                        let f = factor.clamp(0.0, 1.0);
                        let inv = 1.0 - f;
                        [
                            a[0] * inv + b[0] * f,
                            a[1] * inv + b[1] * f,
                            a[2] * inv + b[2] * f,
                            a[3] * inv + b[3] * f,
                        ]
                    }
                    ShaderNodeKind::Add { gain } => {
                        let a = get(p_a, &regs);
                        let b = p_b.map(|i| regs[i]).unwrap_or([0.0; 4]);
                        let g = gain.clamp(0.0, 3.0);
                        [
                            (a[0] + b[0] * g).max(0.0),
                            (a[1] + b[1] * g).max(0.0),
                            (a[2] + b[2] * g).max(0.0),
                            a[3],
                        ]
                    }
                    ShaderNodeKind::Multiply => {
                        let a = get(p_a, &regs);
                        let b = p_b.map(|i| regs[i]).unwrap_or([1.0; 4]);
                        [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3]]
                    }
                    ShaderNodeKind::OutputColor => get(p_in, &regs),
                };
            }

            let out_v = regs[out_node];
            let inv = 1.0 - blend;
            canvas.pixels[idx] = LinearPremul {
                r: (src.r * inv + out_v[0] * blend).max(0.0),
                g: (src.g * inv + out_v[1] * blend).max(0.0),
                b: (src.b * inv + out_v[2] * blend).max(0.0),
                a: (src.a * inv + out_v[3] * blend).clamp(0.0, 1.0),
            };
        }
    }
}

// ============================================================================
// #71: Voronoi 破砕（3D/2D 破壊シミュレーション）ラスタライザ
// ============================================================================

fn point_in_convex_poly_and_edge_dist(px: f32, py: f32, poly: &[[f32; 2]]) -> Option<f32> {
    let n = poly.len();
    if n < 3 {
        return None;
    }
    let mut pos_sign = false;
    let mut neg_sign = false;
    let mut min_edge = f32::INFINITY;
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let ex = b[0] - a[0];
        let ey = b[1] - a[1];
        let elen = (ex * ex + ey * ey).sqrt().max(1e-5);
        let cross = ex * (py - a[1]) - ey * (px - a[0]);
        if cross > 1e-4 {
            pos_sign = true;
        } else if cross < -1e-4 {
            neg_sign = true;
        }
        if pos_sign && neg_sign {
            return None;
        }
        let d = cross.abs() / elen;
        if d < min_edge {
            min_edge = d;
        }
    }
    Some(min_edge)
}

/// #71: Voronoi 破砕シミュレーション結果を疑似 3D 厚み＆ヒートエッジグロー付きで描画する
pub fn render_voronoi_fracture_item(
    cfg: &VoronoiFractureConfig,
    fluid_cfg: Option<&FluidSimConfig>,
    local_time_sec: f32,
    out_w: u32,
    out_h: u32,
) -> LinearImage {
    let w = out_w.clamp(32, 4096);
    let h = out_h.clamp(32, 4096);
    let mut img = LinearImage::new(w, h, LinearPremul::TRANSPARENT);

    let shards = simulate_voronoi_fracture_at_time(cfg, fluid_cfg, local_time_sec);
    let sx = w as f32 / cfg.width.max(1.0);
    let sy = h as f32 / cfg.height.max(1.0);

    let base_lin = LinearPremul::from_srgb_straight(cfg.base_color);
    let glow_lin = LinearPremul::from_srgb_straight(cfg.edge_glow_color);
    let extrude = cfg.extrude_3d_depth.clamp(0.0, 48.0) * sx.min(sy);

    let mut world_poly = Vec::with_capacity(12);
    let mut side_poly = Vec::with_capacity(12);

    for shard in &shards {
        let (sa, ca) = shard.angle_rad.sin_cos();
        let perspective = (1.0 + shard.z_offset * 0.14).clamp(0.6, 1.8);
        let cx = shard.pos_px[0] * sx;
        let cy = shard.pos_px[1] * sy;

        world_poly.clear();
        let mut min_x = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;

        for &lp in &shard.polygon_local_px {
            let rx = (lp[0] * ca - lp[1] * sa) * sx * perspective + cx;
            let ry = (lp[0] * sa + lp[1] * ca) * sy * perspective + cy;
            min_x = min_x.min(rx);
            max_x = max_x.max(rx);
            min_y = min_y.min(ry);
            max_y = max_y.max(ry);
            world_poly.push([rx, ry]);
        }

        // 1. 疑似 3D 押し出し側面シャドウ（厚みがある場合）
        if extrude > 0.8 {
            let ox = extrude * 0.45;
            let oy = extrude * 0.55;
            side_poly.clear();
            for &p in &world_poly {
                side_poly.push([p[0] + ox, p[1] + oy]);
            }
            let bx0 = ((min_x + ox).floor() as i32).clamp(0, w as i32 - 1);
            let bx1 = ((max_x + ox).ceil() as i32).clamp(0, w as i32 - 1);
            let by0 = ((min_y + oy).floor() as i32).clamp(0, h as i32 - 1);
            let by1 = ((max_y + oy).ceil() as i32).clamp(0, h as i32 - 1);
            let side_col = LinearPremul {
                r: base_lin.r * 0.42,
                g: base_lin.g * 0.42,
                b: base_lin.b * 0.46,
                a: base_lin.a * 0.92,
            };
            for py in by0..=by1 {
                let fy = py as f32 + 0.5;
                let row = py as usize * w as usize;
                for px in bx0..=bx1 {
                    if point_in_convex_poly_and_edge_dist(px as f32 + 0.5, fy, &side_poly).is_some()
                    {
                        let dst = &mut img.pixels[row + px as usize];
                        let inv = 1.0 - side_col.a;
                        dst.r = side_col.r + dst.r * inv;
                        dst.g = side_col.g + dst.g * inv;
                        dst.b = side_col.b + dst.b * inv;
                        dst.a = side_col.a + dst.a * inv;
                    }
                }
            }
        }

        // 2. 前面シャード（シェーディング＋破断面エッジグロー）
        let x0 = (min_x.floor() as i32).clamp(0, w as i32 - 1);
        let x1 = (max_x.ceil() as i32).clamp(0, w as i32 - 1);
        let y0 = (min_y.floor() as i32).clamp(0, h as i32 - 1);
        let y1 = (max_y.ceil() as i32).clamp(0, h as i32 - 1);
        let shade = (0.82 + 0.25 * shard.angle_rad.cos()).clamp(0.55, 1.25);

        for py in y0..=y1 {
            let fy = py as f32 + 0.5;
            let row = py as usize * w as usize;
            for px in x0..=x1 {
                if let Some(edge_d) =
                    point_in_convex_poly_and_edge_dist(px as f32 + 0.5, fy, &world_poly)
                {
                    let aa = edge_d.clamp(0.0, 1.0);
                    let edge_factor =
                        (1.0 - (edge_d / 2.8).clamp(0.0, 1.0)) * (0.25 + shard.heat_glow * 0.85);
                    let a = (base_lin.a * aa).clamp(0.0, 1.0);
                    let r = (base_lin.r * shade + glow_lin.r * edge_factor) * aa;
                    let g = (base_lin.g * shade + glow_lin.g * edge_factor) * aa;
                    let b = (base_lin.b * shade + glow_lin.b * edge_factor) * aa;
                    let dst = &mut img.pixels[row + px as usize];
                    let inv = 1.0 - a;
                    dst.r = r + dst.r * inv;
                    dst.g = g + dst.g * inv;
                    dst.b = b + dst.b * inv;
                    dst.a = a + dst.a * inv;
                }
            }
        }
    }

    img
}

// ============================================================================
// #72: OpenEXR 16-bit Multi-Channel 抽出 ＆ 深度/法線マップ駆動 3D リライティング
// ============================================================================

/// OpenEXR 16-bit Multi-Channel フレームから指定チャンネル（Beauty / Z-Depth / Normal / Alpha）を `LinearImage` へ抽出する
pub fn render_exr_channel_image(
    exr: &ExrMultiChannelFrame,
    channel: ExrChannelKind,
    out_w: u32,
    out_h: u32,
) -> LinearImage {
    let w = out_w.max(1);
    let h = out_h.max(1);
    let mut img = LinearImage::new(w, h, LinearPremul::TRANSPARENT);
    let ew = exr.width.max(1) as usize;
    let eh = exr.height.max(1) as usize;

    for y in 0..h as usize {
        let sy = (y * eh / h as usize).min(eh - 1);
        let row = y * w as usize;
        for x in 0..w as usize {
            let sx = (x * ew / w as usize).min(ew - 1);
            let si = sy * ew + sx;
            img.pixels[row + x] = match channel {
                ExrChannelKind::BeautyRgba => {
                    let c = exr.beauty_rgba[si];
                    let a = c[3].clamp(0.0, 1.0);
                    LinearPremul {
                        r: c[0].max(0.0) * a,
                        g: c[1].max(0.0) * a,
                        b: c[2].max(0.0) * a,
                        a,
                    }
                }
                ExrChannelKind::DepthZ => {
                    let z_vis = (1.0 - (exr.depth_z[si] / 5.0)).clamp(0.0, 1.0);
                    LinearPremul {
                        r: z_vis,
                        g: z_vis,
                        b: z_vis,
                        a: 1.0,
                    }
                }
                ExrChannelKind::NormalRgb => {
                    let n = exr.normal_xyz[si];
                    LinearPremul {
                        r: (n[0] * 0.5 + 0.5).clamp(0.0, 1.0),
                        g: (n[1] * 0.5 + 0.5).clamp(0.0, 1.0),
                        b: (n[2] * 0.5 + 0.5).clamp(0.0, 1.0),
                        a: 1.0,
                    }
                }
                ExrChannelKind::Alpha => {
                    let a = exr.beauty_rgba[si][3].clamp(0.0, 1.0);
                    LinearPremul {
                        r: a,
                        g: a,
                        b: a,
                        a: 1.0,
                    }
                }
            };
        }
    }
    img
}

/// 任意の `LinearImage` の輝度 Sobel 勾配から法線マップ＆擬似 Z-Depth G-Buffer を自動推定する
fn synthesize_gbuffer_from_image(
    img: &LinearImage,
    normal_strength: f32,
) -> (Vec<[f32; 3]>, Vec<f32>) {
    let w = img.width as usize;
    let h = img.height as usize;
    let n = w * h;
    let luma: Vec<f32> = img
        .pixels
        .iter()
        .map(|p| p.luma().clamp(0.0, 2.0))
        .collect();
    let mut normals = vec![[0.0f32, 0.0, 1.0]; n];
    let mut depths = vec![2.5f32; n];
    let ns = normal_strength.clamp(0.0, 3.0) * 2.4;

    for y in 0..h {
        let ym = y.saturating_sub(1);
        let yp = (y + 1).min(h - 1);
        for x in 0..w {
            let xm = x.saturating_sub(1);
            let xp = (x + 1).min(w - 1);
            let gx = (luma[y * w + xp] - luma[y * w + xm]) * ns;
            let gy = (luma[yp * w + x] - luma[ym * w + x]) * ns;
            let len = (gx * gx + gy * gy + 1.0).sqrt();
            normals[y * w + x] = [-gx / len, gy / len, 1.0 / len];
            // 高輝度・高アルファほど手前と推定
            let p = img.pixels[y * w + x];
            depths[y * w + x] = (3.8 - luma[y * w + x].min(1.5) * 1.4 - p.a * 0.6).clamp(0.6, 5.0);
        }
    }
    (normals, depths)
}

/// #72: 深度/法線マップ駆動 3D ポストリライティング ＆ OpenEXR 16-bit Multi-Channel 合成パス
pub fn apply_photo_relight_pass(
    canvas: &mut LinearImage,
    cfg: &PhotoRelightConfig,
    base_dir: Option<&Path>,
) {
    if !cfg.enabled {
        return;
    }
    let w = canvas.width as usize;
    let h = canvas.height as usize;
    if w == 0 || h == 0 {
        return;
    }

    // OpenEXR ファイル指定があれば読込、なければフレーム輝度勾配から G-Buffer を自動生成
    let loaded_exr = cfg.exr_path.as_deref().and_then(|p| {
        if p.trim().is_empty() {
            return None;
        }
        let path = Path::new(p);
        let full = if path.is_absolute() {
            path.to_path_buf()
        } else if let Some(dir) = base_dir {
            dir.join(path)
        } else {
            path.to_path_buf()
        };
        let bytes = std::fs::read(full).ok()?;
        decode_openexr_half_multichannel(&bytes).ok()
    });

    let (normals, depths): (Vec<[f32; 3]>, Vec<f32>) = if let Some(ref exr) = loaded_exr {
        let ew = exr.width.max(1) as usize;
        let eh = exr.height.max(1) as usize;
        let mut norms = vec![[0.0f32, 0.0, 1.0]; w * h];
        let mut deps = vec![2.5f32; w * h];
        for y in 0..h {
            let sy = (y * eh / h).min(eh - 1);
            for x in 0..w {
                let sx = (x * ew / w).min(ew - 1);
                let si = sy * ew + sx;
                let di = y * w + x;
                norms[di] = exr.normal_xyz[si];
                deps[di] = exr.depth_z[si];
                if cfg.composite_exr_beauty_over_scene {
                    let bc = exr.beauty_rgba[si];
                    let a = bc[3].clamp(0.0, 1.0);
                    let dst = &mut canvas.pixels[di];
                    let inv = 1.0 - a;
                    dst.r = bc[0].max(0.0) * a + dst.r * inv;
                    dst.g = bc[1].max(0.0) * a + dst.g * inv;
                    dst.b = bc[2].max(0.0) * a + dst.b * inv;
                    dst.a = (a + dst.a * inv).clamp(0.0, 1.0);
                }
            }
        }
        (norms, deps)
    } else {
        synthesize_gbuffer_from_image(canvas, cfg.normal_strength)
    };

    let amb = cfg.ambient_strength.clamp(0.0, 2.0);
    let fog_strength = cfg.depth_fog_strength.clamp(0.0, 1.0);
    let fog_rgb = [
        srgb_to_linear(cfg.depth_fog_color.r),
        srgb_to_linear(cfg.depth_fog_color.g),
        srgb_to_linear(cfg.depth_fog_color.b),
    ];

    // 1. マルチライト 3D ポストリライティング
    for y in 0..h {
        let vy = (y as f32 + 0.5) / h as f32;
        let row = y * w;
        for x in 0..w {
            let ux = (x as f32 + 0.5) / w as f32;
            let idx = row + x;
            let px = &mut canvas.pixels[idx];
            if px.a <= 1e-5 {
                continue;
            }
            let n = normals[idx];
            let z = depths[idx];

            let mut diff_r = amb;
            let mut diff_g = amb;
            let mut diff_b = amb;
            let mut spec_r = 0.0f32;
            let mut spec_g = 0.0f32;
            let mut spec_b = 0.0f32;

            for light in &cfg.lights {
                if !light.enabled || light.intensity <= 1e-4 {
                    continue;
                }
                let lx = light.position_norm[0] - ux;
                let ly = vy - light.position_norm[1];
                let lz = light.position_norm[2].max(0.08);
                let ldist = (lx * lx + ly * ly + lz * lz).sqrt().max(0.05);
                let ldir = [lx / ldist, ly / ldist, lz / ldist];
                let ndl = (n[0] * ldir[0] + n[1] * ldir[1] + n[2] * ldir[2]).max(0.0);

                // Blinn-Phong ハーフベクトル鏡面反射
                let hx = ldir[0];
                let hy = ldir[1];
                let hz = ldir[2] + 1.0;
                let hlen = (hx * hx + hy * hy + hz * hz).sqrt().max(1e-5);
                let ndh = ((n[0] * hx + n[1] * hy + n[2] * hz) / hlen).max(0.0);
                let spec = ndh.powf(light.specular_power.clamp(2.0, 128.0)) * 0.28;
                let atten = light.intensity / (1.0 + ldist * ldist * 1.35);

                let lr = srgb_to_linear(light.color.r) * atten;
                let lg = srgb_to_linear(light.color.g) * atten;
                let lb = srgb_to_linear(light.color.b) * atten;

                diff_r += lr * ndl;
                diff_g += lg * ndl;
                diff_b += lb * ndl;
                spec_r += lr * spec * px.a;
                spec_g += lg * spec * px.a;
                spec_b += lb * spec * px.a;
            }

            let mut r = (px.r * diff_r + spec_r).max(0.0);
            let mut g = (px.g * diff_g + spec_g).max(0.0);
            let mut b = (px.b * diff_b + spec_b).max(0.0);

            // Z-Depth 深度フォグ
            if fog_strength > 1e-4 {
                let f = (((z - cfg.depth_focus_z).max(0.0) / 3.2).clamp(0.0, 1.0) * fog_strength)
                    .clamp(0.0, 0.85);
                let inv = 1.0 - f;
                r = r * inv + fog_rgb[0] * px.a * f;
                g = g * inv + fog_rgb[1] * px.a * f;
                b = b * inv + fog_rgb[2] * px.a * f;
            }

            px.r = r;
            px.g = g;
            px.b = b;
        }
    }

    // 2. Z-Depth 駆動 深度ボケ（フォーカス面から離れたピクセルのみ可変半径ブラー）
    if cfg.depth_bokeh_strength > 0.02 {
        let src = canvas.pixels.clone();
        let max_r = (cfg.depth_bokeh_strength.clamp(0.0, 1.5) * 4.0).round() as i32;
        if max_r >= 1 {
            for y in 0..h {
                for x in 0..w {
                    let idx = y * w + x;
                    let coc = ((depths[idx] - cfg.depth_focus_z).abs() * cfg.depth_bokeh_strength)
                        .clamp(0.0, 1.0);
                    let rad = (coc * max_r as f32).round() as i32;
                    if rad <= 0 {
                        continue;
                    }
                    let mut ar = 0.0f32;
                    let mut ag = 0.0f32;
                    let mut ab = 0.0f32;
                    let mut aa = 0.0f32;
                    let mut cnt = 0.0f32;
                    for dy in -rad..=rad {
                        let sy = (y as i32 + dy).clamp(0, h as i32 - 1) as usize;
                        for dx in -rad..=rad {
                            if dx * dx + dy * dy > rad * rad + 1 {
                                continue;
                            }
                            let sx = (x as i32 + dx).clamp(0, w as i32 - 1) as usize;
                            let p = src[sy * w + sx];
                            ar += p.r;
                            ag += p.g;
                            ab += p.b;
                            aa += p.a;
                            cnt += 1.0;
                        }
                    }
                    if cnt > 0.0 {
                        let inv = 1.0 / cnt;
                        canvas.pixels[idx] = LinearPremul {
                            r: ar * inv,
                            g: ag * inv,
                            b: ab * inv,
                            a: aa * inv,
                        };
                    }
                }
            }
        }
    }
}

/// ノード合成空間（`CompositeNodeKind::Relight3D`）向け 1 ライト 3D リライティングラッパー
#[allow(clippy::too_many_arguments)]
pub fn apply_relight_3d_node(
    canvas: &mut LinearImage,
    light_x: f32,
    light_y: f32,
    light_z: f32,
    intensity: f32,
    color: RgbaColor,
    depth_focus_z: f32,
    bokeh_strength: f32,
) {
    let cfg = PhotoRelightConfig {
        enabled: true,
        exr_path: None,
        lights: vec![RelightLight3D {
            enabled: true,
            position_norm: [light_x, light_y, light_z.max(0.08)],
            color,
            intensity,
            specular_power: 28.0,
        }],
        ambient_strength: 0.35,
        normal_strength: 1.1,
        depth_focus_z,
        depth_bokeh_strength: bokeh_strength,
        depth_fog_strength: 0.0,
        depth_fog_color: RgbaColor::BLACK,
        composite_exr_beauty_over_scene: false,
    };
    apply_photo_relight_pass(canvas, &cfg, None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ve_core::{ShaderGraphPreset, VoronoiFracturePreset};

    #[test]
    fn v130_wgsl_and_all_visual_shader_graph_presets_pass_naga_validation() {
        assert!(
            validate_wgsl(VOLUMETRIC_RELIGHT_V130_WGSL).is_ok(),
            "VOLUMETRIC_RELIGHT_V130_WGSL must pass naga validation: {:?}",
            validate_wgsl(VOLUMETRIC_RELIGHT_V130_WGSL)
        );
        for &preset in ShaderGraphPreset::ALL {
            let g = VisualShaderGraphConfig::from_preset(preset);
            let (_wgsl, ok) = compile_and_validate_visual_shader_graph(&g).unwrap();
            assert!(ok);
        }
    }

    #[test]
    fn v130_skinned_3d_volumetric_voronoi_and_relight_render_visibly() {
        let char_cfg = SkinnedCharacter3DConfig::default();
        let img = render_skinned_character_3d(
            &char_cfg,
            None,
            &Light3D::default(),
            &Lighting3DAdvConfig::default(),
            0.5,
            128,
            128,
        );
        assert!(img.pixels.iter().any(|p| p.a > 0.5));

        let frac_cfg = VoronoiFractureConfig::from_preset(VoronoiFracturePreset::GlassShatter);
        let frac_img = render_voronoi_fracture_item(&frac_cfg, None, 0.75, 160, 100);
        assert!(frac_img.pixels.iter().any(|p| p.a > 0.5));

        let mut frame = LinearImage::new(
            96,
            64,
            LinearPremul {
                r: 0.15,
                g: 0.18,
                b: 0.25,
                a: 1.0,
            },
        );
        let before = frame.pixels.clone();
        apply_volumetric_vfx_pass(
            &mut frame,
            &VolumetricVfxConfig::from_preset(VolumetricPreset::NeonLaserBeams),
            0.4,
        );
        assert_ne!(frame.pixels, before);

        let after_vol = frame.pixels.clone();
        apply_visual_shader_graph_pass(
            &mut frame,
            &VisualShaderGraphConfig::from_preset(ShaderGraphPreset::EnergyShieldHex),
            0.4,
        );
        assert_ne!(frame.pixels, after_vol);

        let exr = ExrMultiChannelFrame::synthetic_studio_sphere(64, 48);
        let depth_img = render_exr_channel_image(&exr, ExrChannelKind::DepthZ, 64, 48);
        assert!(depth_img.pixels.iter().any(|p| p.r > 0.5));
        let mut relit = render_exr_channel_image(&exr, ExrChannelKind::BeautyRgba, 64, 48);
        let pre_relit = relit.pixels.clone();
        apply_photo_relight_pass(
            &mut relit,
            &PhotoRelightConfig {
                enabled: true,
                ..PhotoRelightConfig::default()
            },
            None,
        );
        assert_ne!(relit.pixels, pre_relit);
    }
}
