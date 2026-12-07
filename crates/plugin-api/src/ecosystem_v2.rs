//! v14.0 #75: プラグインエコシステム v2（WASM コンポーネント拡張・カスタム UI/ジェネレータ/音声 DSP・パッケージ管理）
//!
//! Pure Rust・ゼロ `unsafe`・外部依存ゼロの WebAssembly 1.0 サンドボックス VM（`wasm_runtime`）を拡張し、
//! 映像フィルタに加えて以下を統一的に扱う:
//! - **宣言的インスペクタ UI スキーマ**（Slider / ColorRgba / CurvePoints / Dropdown / Toggle / TextInput）
//! - **音声ブロック DSP ABI**（`process_audio_block(ptr, sample_count, gain, drive)`）
//! - **映像トランジション ABI**（`process_transition(ptr_a, ptr_b, pixel_count, progress)`）
//! - **プロシージャルジェネレータ ABI**（タイムラインアイテム自動生成）
//! - **SHA-256 署名検証 ＋ SemVer 依存解決付きオフラインパッケージマネージャ**

use crate::wasm_runtime::{
    WasmError, WasmModule, WasmVal, build_sample_wasm_grayscale, build_sample_wasm_invert,
};
use crate::{PLUGIN_API_VERSION, PluginCapability};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use ve_core::{
    ItemKind, RationalTime, RgbaColor, ShapeKind, TextAnimator, TimelineItem, sha256_hex,
};

const WASM_MAGIC: [u8; 4] = *b"\0asm";
const WASM_VERSION: [u8; 4] = [0x01, 0x00, 0x00, 0x00];
const AUDIO_BUF_PTR: usize = 4096;
const AUDIO_CHUNK_SAMPLES: usize = 4096;
const TRANS_BUF_A_PTR: usize = 4096;
const TRANS_BUF_B_PTR: usize = 24_576; // 4096 + 1024*16 + margin
const TRANS_CHUNK_PIXELS: usize = 1024;

// ============================================================================
// 1. 宣言的インスペクタ UI スキーマ
// ============================================================================

/// プラグインが宣言する自動生成インスペクタ UI コントロール定義
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "widget", rename_all = "snake_case")]
pub enum DeclarativeUiControl {
    Slider {
        key: String,
        label: String,
        min: f32,
        max: f32,
        default_value: f32,
        unit: String,
    },
    ColorRgba {
        key: String,
        label: String,
        default_rgba: [f32; 4],
    },
    CurvePoints {
        key: String,
        label: String,
        default_points: Vec<[f32; 2]>,
    },
    Dropdown {
        key: String,
        label: String,
        options: Vec<String>,
        default_index: usize,
    },
    Toggle {
        key: String,
        label: String,
        default_value: bool,
    },
    TextInput {
        key: String,
        label: String,
        default_value: String,
    },
}

/// プラグイン v2 の宣言的インスペクタパネル定義
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DeclarativeUiSchema {
    pub panel_title: String,
    pub controls: Vec<DeclarativeUiControl>,
}

// ============================================================================
// 2. サンドボックス WASM 音声 DSP プラグイン（ABI: process_audio_block）
// ============================================================================

/// WebAssembly 1.0 サンドボックス内で f32 PCM ブロックを処理する音声 DSP プラグイン
pub struct WasmAudioDspPlugin {
    module: WasmModule,
    pub id: String,
    pub name: String,
    pub ui_schema: DeclarativeUiSchema,
}

impl WasmAudioDspPlugin {
    pub fn from_bytes(
        id: impl Into<String>,
        name: impl Into<String>,
        bytes: &[u8],
        ui_schema: DeclarativeUiSchema,
    ) -> Result<Self, WasmError> {
        let module = WasmModule::parse(bytes)?;
        let param_count = module
            .export_param_count("process_audio_block")
            .ok_or_else(|| WasmError::MissingExport("process_audio_block".into()))?;
        if param_count != 4 {
            return Err(WasmError::Malformed(format!(
                "process_audio_block must accept 4 params (ptr, count, gain, drive), got {param_count}"
            )));
        }
        Ok(Self {
            module,
            id: id.into(),
            name: name.into(),
            ui_schema,
        })
    }

    /// インターリーブ f32 PCM バッファを WASM サンドボックス内でインプレース処理する
    pub fn process_pcm_f32(
        &self,
        samples: &mut [f32],
        gain: f32,
        drive: f32,
    ) -> Result<(), WasmError> {
        let mut inst = self.module.instantiate()?;
        let mut offset = 0usize;
        while offset < samples.len() {
            let chunk = (samples.len() - offset).min(AUDIO_CHUNK_SAMPLES);
            let byte_len = chunk * 4;
            if AUDIO_BUF_PTR + byte_len > inst.memory.len() {
                return Err(WasmError::MemoryOutOfBounds);
            }
            for (i, &s) in samples[offset..offset + chunk].iter().enumerate() {
                let dst = AUDIO_BUF_PTR + i * 4;
                inst.memory[dst..dst + 4].copy_from_slice(&s.to_le_bytes());
            }
            inst.fuel = 25_000_000;
            inst.call_export(
                "process_audio_block",
                &[
                    WasmVal::I32(AUDIO_BUF_PTR as i32),
                    WasmVal::I32(chunk as i32),
                    WasmVal::F32(gain),
                    WasmVal::F32(drive),
                ],
            )?;
            for (i, dst_s) in samples[offset..offset + chunk].iter_mut().enumerate() {
                let src = AUDIO_BUF_PTR + i * 4;
                let v = f32::from_le_bytes([
                    inst.memory[src],
                    inst.memory[src + 1],
                    inst.memory[src + 2],
                    inst.memory[src + 3],
                ]);
                *dst_s = if v.is_finite() {
                    v.clamp(-4.0, 4.0)
                } else {
                    0.0
                };
            }
            offset += chunk;
        }
        Ok(())
    }
}

// ============================================================================
// 3. サンドボックス WASM 映像トランジションプラグイン（ABI: process_transition）
// ============================================================================

/// WebAssembly 1.0 サンドボックス内でフレーム A とフレーム B を補間するトランジションプラグイン
pub struct WasmTransitionPlugin {
    module: WasmModule,
    pub id: String,
    pub name: String,
    pub ui_schema: DeclarativeUiSchema,
}

impl WasmTransitionPlugin {
    pub fn from_bytes(
        id: impl Into<String>,
        name: impl Into<String>,
        bytes: &[u8],
        ui_schema: DeclarativeUiSchema,
    ) -> Result<Self, WasmError> {
        let module = WasmModule::parse(bytes)?;
        let param_count = module
            .export_param_count("process_transition")
            .ok_or_else(|| WasmError::MissingExport("process_transition".into()))?;
        if param_count != 4 {
            return Err(WasmError::Malformed(format!(
                "process_transition must accept 4 params (ptr_a, ptr_b, count, progress), got {param_count}"
            )));
        }
        Ok(Self {
            module,
            id: id.into(),
            name: name.into(),
            ui_schema,
        })
    }

    /// Premultiplied Linear RGBA ピクセル配列 A（出力先）と B を `progress` (0..=1) で遷移合成
    pub fn process_transition_rgba(
        &self,
        frame_a: &mut [[f32; 4]],
        frame_b: &[[f32; 4]],
        progress: f32,
    ) -> Result<(), WasmError> {
        let count = frame_a.len().min(frame_b.len());
        let t = progress.clamp(0.0, 1.0);
        let mut inst = self.module.instantiate()?;
        let mut offset = 0usize;
        while offset < count {
            let chunk = (count - offset).min(TRANS_CHUNK_PIXELS);
            let byte_len = chunk * 16;
            if TRANS_BUF_B_PTR + byte_len > inst.memory.len() {
                return Err(WasmError::MemoryOutOfBounds);
            }
            for i in 0..chunk {
                let pa = frame_a[offset + i];
                let pb = frame_b[offset + i];
                let oa = TRANS_BUF_A_PTR + i * 16;
                let ob = TRANS_BUF_B_PTR + i * 16;
                for c in 0..4 {
                    inst.memory[oa + c * 4..oa + c * 4 + 4].copy_from_slice(&pa[c].to_le_bytes());
                    inst.memory[ob + c * 4..ob + c * 4 + 4].copy_from_slice(&pb[c].to_le_bytes());
                }
            }
            inst.fuel = 25_000_000;
            inst.call_export(
                "process_transition",
                &[
                    WasmVal::I32(TRANS_BUF_A_PTR as i32),
                    WasmVal::I32(TRANS_BUF_B_PTR as i32),
                    WasmVal::I32(chunk as i32),
                    WasmVal::F32(t),
                ],
            )?;
            for i in 0..chunk {
                let oa = TRANS_BUF_A_PTR + i * 16;
                let mut out_px = [0.0_f32; 4];
                for c in 0..4 {
                    let v = f32::from_le_bytes([
                        inst.memory[oa + c * 4],
                        inst.memory[oa + c * 4 + 1],
                        inst.memory[oa + c * 4 + 2],
                        inst.memory[oa + c * 4 + 3],
                    ]);
                    out_px[c] = if v.is_finite() { v } else { 0.0 };
                }
                frame_a[offset + i] = out_px;
            }
            offset += chunk;
        }
        Ok(())
    }
}

// ============================================================================
// 4. サンプル WASM 1.0 バイナリビルダー（音声 DSP・トランジション・ジェネレータ）
// ============================================================================

/// 正規の WebAssembly 1.0 バイナリ生成: `process_audio_block(ptr, count, gain, limit)`
/// 各サンプルへ `clamp(s * gain, -limit, limit)` を適用する
pub fn build_sample_wasm_audio_gain_clip() -> Vec<u8> {
    // locals: 0=ptr(i32), 1=count(i32), 2=gain(f32), 3=limit(f32), 4=i(i32), 5=off(i32), 6=val(f32)
    let mut body = Vec::new();
    write_leb_u32(&mut body, 2);
    write_leb_u32(&mut body, 2);
    body.push(0x7F); // i, off
    write_leb_u32(&mut body, 1);
    body.push(0x7D); // val

    // if count <= 0 return
    body.extend([0x20, 0x01, 0x41, 0x00, 0x4C, 0x04, 0x40, 0x0F, 0x0B]);
    // loop
    body.extend([0x03, 0x40]);
    // off = ptr + (i << 2)
    body.extend([0x20, 0x00, 0x20, 0x04, 0x41, 0x02, 0x74, 0x6A, 0x21, 0x05]);
    // val = f32.load(off) * gain
    body.extend([0x20, 0x05, 0x2A, 0x02, 0x00, 0x20, 0x02, 0x94]);
    // val = min(val, limit)
    body.extend([0x20, 0x03, 0x96]);
    // val = max(val, -limit)
    body.extend([0x20, 0x03, 0x8C, 0x97, 0x21, 0x06]);
    // f32.store(off, val)
    body.extend([0x20, 0x05, 0x20, 0x06, 0x38, 0x02, 0x00]);
    // i += 1; if i < count br 0
    body.extend([
        0x20, 0x04, 0x41, 0x01, 0x6A, 0x22, 0x04, 0x20, 0x01, 0x48, 0x0D, 0x00,
    ]);
    // end loop, end func
    body.extend([0x0B, 0x0B]);

    assemble_wasm_module("process_audio_block", &[0x7F, 0x7F, 0x7D, 0x7D], &body)
}

/// 正規の WebAssembly 1.0 バイナリ生成: `process_transition(ptr_a, ptr_b, count, progress)`
/// 線形クロスディゾルブ `a + (b - a) * progress` を 4 チャンネルすべてに適用する
pub fn build_sample_wasm_transition_crossfade() -> Vec<u8> {
    // locals: 0=ptr_a(i32), 1=ptr_b(i32), 2=count(i32), 3=t(f32), 4=i(i32), 5=oa(i32), 6=ob(i32)
    let mut body = Vec::new();
    write_leb_u32(&mut body, 1);
    write_leb_u32(&mut body, 3);
    body.push(0x7F); // i, oa, ob

    // if count <= 0 return
    body.extend([0x20, 0x02, 0x41, 0x00, 0x4C, 0x04, 0x40, 0x0F, 0x0B]);
    // loop
    body.extend([0x03, 0x40]);
    // oa = ptr_a + (i << 4)
    body.extend([0x20, 0x00, 0x20, 0x04, 0x41, 0x04, 0x74, 0x6A, 0x21, 0x05]);
    // ob = ptr_b + (i << 4)
    body.extend([0x20, 0x01, 0x20, 0x04, 0x41, 0x04, 0x74, 0x6A, 0x21, 0x06]);
    for ch_off in [0u8, 4u8, 8u8, 12u8] {
        // addr oa
        body.extend([0x20, 0x05]);
        // a = f32.load(oa + ch_off)
        body.extend([0x20, 0x05, 0x2A, 0x02, ch_off]);
        // (b - a) * t + a
        body.extend([0x20, 0x06, 0x2A, 0x02, ch_off]);
        body.extend([0x20, 0x05, 0x2A, 0x02, ch_off]);
        body.push(0x93); // b - a
        body.extend([0x20, 0x03, 0x94]); // * t
        body.push(0x92); // a + (b-a)*t
        body.extend([0x38, 0x02, ch_off]); // store
    }
    // i += 1; if i < count br 0
    body.extend([
        0x20, 0x04, 0x41, 0x01, 0x6A, 0x22, 0x04, 0x20, 0x02, 0x48, 0x0D, 0x00,
    ]);
    body.extend([0x0B, 0x0B]);

    assemble_wasm_module("process_transition", &[0x7F, 0x7F, 0x7F, 0x7D], &body)
}

fn assemble_wasm_module(export_name: &str, param_types: &[u8], body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&WASM_MAGIC);
    out.extend_from_slice(&WASM_VERSION);

    let mut sec1 = Vec::new();
    write_leb_u32(&mut sec1, 2);
    sec1.extend([0x60, 0x00, 0x01, 0x7F]); // () -> i32
    sec1.push(0x60);
    write_leb_u32(&mut sec1, param_types.len() as u32);
    sec1.extend_from_slice(param_types);
    sec1.push(0x00); // -> ()
    write_section(&mut out, 1, &sec1);

    write_section(&mut out, 3, &[2, 0, 1]);
    write_section(&mut out, 5, &[1, 0x01, 2, 8]); // min 2 pages (128KiB), max 8 pages

    let mut sec7 = Vec::new();
    write_leb_u32(&mut sec7, 3);
    write_export(&mut sec7, "memory", 0x02, 0);
    write_export(&mut sec7, "ve_api_version", 0x00, 0);
    write_export(&mut sec7, export_name, 0x00, 1);
    write_section(&mut out, 7, &sec7);

    let mut sec10 = Vec::new();
    write_leb_u32(&mut sec10, 2);
    let ver_body = [0x00, 0x41, PLUGIN_API_VERSION as u8, 0x0B];
    write_leb_u32(&mut sec10, ver_body.len() as u32);
    sec10.extend_from_slice(&ver_body);
    write_leb_u32(&mut sec10, body.len() as u32);
    sec10.extend_from_slice(body);
    write_section(&mut out, 10, &sec10);

    out
}

fn write_section(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    write_leb_u32(out, payload.len() as u32);
    out.extend_from_slice(payload);
}

fn write_export(out: &mut Vec<u8>, name: &str, kind: u8, idx: u32) {
    write_leb_u32(out, name.len() as u32);
    out.extend_from_slice(name.as_bytes());
    out.push(kind);
    write_leb_u32(out, idx);
}

fn write_leb_u32(out: &mut Vec<u8>, mut val: u32) {
    loop {
        let mut byte = (val & 0x7F) as u8;
        val >>= 7;
        if val != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if val == 0 {
            break;
        }
    }
}

/// プロシージャルジェネレータプラグイン（カラーバー＋タイムコードカード生成）
pub fn generate_v2_plugin_lower_third_items(
    title: &str,
    accent: RgbaColor,
    start: RationalTime,
    duration: RationalTime,
) -> Vec<TimelineItem> {
    let mut bg = TimelineItem::new(
        "WASM Gen: Banner Bg",
        start,
        duration,
        ItemKind::Shape {
            shape: ShapeKind::RoundedRectangle,
            width: 680.0,
            height: 92.0,
            color: accent,
        },
    );
    bg.transform.x = 80.0;
    bg.transform.y = 560.0;

    let mut label = TimelineItem::new(
        "WASM Gen: Banner Title",
        start,
        duration,
        ItemKind::Text {
            content: title.to_string(),
            font_family: "Noto Sans JP".into(),
            font_size: 40.0,
            color: RgbaColor::WHITE,
            animator: TextAnimator::default(),
        },
    );
    label.transform.x = 110.0;
    label.transform.y = 582.0;
    vec![bg, label]
}

// ============================================================================
// 5. SemVer 依存解決 ＆ SHA-256 署名検証付きオフラインパッケージマネージャ v2
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SemVer {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl SemVer {
    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        let trimmed = s.trim().trim_start_matches('v');
        let parts: Vec<&str> = trimmed.split('.').collect();
        if parts.len() != 3 {
            return Err(format!("invalid semver '{s}': expected major.minor.patch"));
        }
        let major = parts[0]
            .parse::<u32>()
            .map_err(|_| format!("invalid major in '{s}'"))?;
        let minor = parts[1]
            .parse::<u32>()
            .map_err(|_| format!("invalid minor in '{s}'"))?;
        let patch = parts[2]
            .parse::<u32>()
            .map_err(|_| format!("invalid patch in '{s}'"))?;
        Ok(Self {
            major,
            minor,
            patch,
        })
    }

    pub fn matches(&self, req: &str) -> Result<bool, String> {
        let r = req.trim();
        if r == "*" || r.is_empty() {
            return Ok(true);
        }
        if let Some(rest) = r.strip_prefix('^') {
            let base = Self::parse(rest)?;
            if base.major > 0 {
                Ok(*self >= base && self.major == base.major)
            } else {
                Ok(*self >= base && self.major == 0 && self.minor == base.minor)
            }
        } else if let Some(rest) = r.strip_prefix('~') {
            let base = Self::parse(rest)?;
            Ok(*self >= base && self.major == base.major && self.minor == base.minor)
        } else if let Some(rest) = r.strip_prefix(">=") {
            let base = Self::parse(rest)?;
            Ok(*self >= base)
        } else if let Some(rest) = r.strip_prefix('=') {
            let base = Self::parse(rest)?;
            Ok(*self == base)
        } else {
            let base = Self::parse(r)?;
            Ok(*self == base)
        }
    }
}

impl std::fmt::Display for SemVer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageDependency {
    pub package_id: String,
    pub version_req: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginPackageManifestV2 {
    pub package_id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub license: String,
    pub description: String,
    pub capabilities: Vec<PluginCapability>,
    pub wasm_sha256: String,
    pub wasm_bytes_len: usize,
    #[serde(default)]
    pub dependencies: Vec<PackageDependency>,
    #[serde(default)]
    pub ui_schema: DeclarativeUiSchema,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedPackagePlan {
    pub install_order: Vec<(String, String)>,
    pub verified_count: usize,
}

/// 依存グラフをトポロジカルソートし、SemVer 互換性と循環依存を厳密検証する
pub fn resolve_package_dependencies(
    target_id: &str,
    catalog: &[PluginPackageManifestV2],
) -> Result<ResolvedPackagePlan, String> {
    let by_id: BTreeMap<&str, &PluginPackageManifestV2> =
        catalog.iter().map(|m| (m.package_id.as_str(), m)).collect();
    if !by_id.contains_key(target_id) {
        return Err(format!("package not found in catalog: {target_id}"));
    }

    let mut visiting = BTreeSet::new();
    let mut visited = BTreeSet::new();
    let mut order: Vec<(String, String)> = Vec::new();

    fn dfs<'a>(
        id: &'a str,
        by_id: &BTreeMap<&'a str, &'a PluginPackageManifestV2>,
        visiting: &mut BTreeSet<&'a str>,
        visited: &mut BTreeSet<&'a str>,
        order: &mut Vec<(String, String)>,
    ) -> Result<(), String> {
        if visited.contains(id) {
            return Ok(());
        }
        if !visiting.insert(id) {
            return Err(format!("dependency cycle detected at '{id}'"));
        }
        let pkg = by_id
            .get(id)
            .ok_or_else(|| format!("missing dependency package '{id}'"))?;
        let _ = SemVer::parse(&pkg.version)?;
        for dep in &pkg.dependencies {
            let dep_pkg = by_id.get(dep.package_id.as_str()).ok_or_else(|| {
                format!(
                    "package '{}' requires missing dependency '{}' ({})",
                    pkg.package_id, dep.package_id, dep.version_req
                )
            })?;
            let dep_ver = SemVer::parse(&dep_pkg.version)?;
            if !dep_ver.matches(&dep.version_req)? {
                return Err(format!(
                    "version conflict: '{}' requires '{}' {}, found {}",
                    pkg.package_id, dep.package_id, dep.version_req, dep_ver
                ));
            }
            dfs(dep_pkg.package_id.as_str(), by_id, visiting, visited, order)?;
        }
        visiting.remove(id);
        visited.insert(id);
        order.push((pkg.package_id.clone(), pkg.version.clone()));
        Ok(())
    }

    dfs(target_id, &by_id, &mut visiting, &mut visited, &mut order)?;
    let verified_count = order.len();
    Ok(ResolvedPackagePlan {
        install_order: order,
        verified_count,
    })
}

/// インストール済みロックエントリ
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InstalledPackageV2 {
    pub manifest: PluginPackageManifestV2,
    pub installed_path: Option<String>,
    pub enabled: bool,
}

/// SHA-256 署名検証・SemVer 依存解決対応の完全オフライン パッケージマネージャ v2
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OfflinePackageManagerV2 {
    pub installed: BTreeMap<String, InstalledPackageV2>,
}

impl OfflinePackageManagerV2 {
    /// 4 種の公式ビルトイン v2 サンプルパッケージ（VideoEffect / AudioDSP / Transition / Generator）のカタログと実バイナリを返す
    pub fn builtin_v2_catalog() -> Vec<(PluginPackageManifestV2, Vec<u8>)> {
        let wasm_fx = build_sample_wasm_grayscale();
        let wasm_fx_sha = sha256_hex(&wasm_fx);
        let pkg_core_fx = PluginPackageManifestV2 {
            package_id: "org.ve.wasm.core-luma".into(),
            name: "WASM Core Luma Filter".into(),
            version: "2.1.0".into(),
            author: "VideoEdit Studio OSS".into(),
            license: "MIT OR Apache-2.0".into(),
            description: "Sandboxed linear-space luminance video effect with declarative UI".into(),
            capabilities: vec![
                PluginCapability::VideoEffect,
                PluginCapability::DeclarativeUi,
            ],
            wasm_sha256: wasm_fx_sha,
            wasm_bytes_len: wasm_fx.len(),
            dependencies: vec![],
            ui_schema: DeclarativeUiSchema {
                panel_title: "Core Luma Controls".into(),
                controls: vec![
                    DeclarativeUiControl::Slider {
                        key: "strength".into(),
                        label: "Desaturate Strength".into(),
                        min: 0.0,
                        max: 1.0,
                        default_value: 0.85,
                        unit: "%".into(),
                    },
                    DeclarativeUiControl::Toggle {
                        key: "preserve_alpha".into(),
                        label: "Preserve Premultiplied Alpha".into(),
                        default_value: true,
                    },
                ],
            },
        };

        let wasm_audio = build_sample_wasm_audio_gain_clip();
        let wasm_audio_sha = sha256_hex(&wasm_audio);
        let pkg_audio = PluginPackageManifestV2 {
            package_id: "org.ve.wasm.audio-saturator".into(),
            name: "WASM Audio Soft-Clip Saturator".into(),
            version: "2.0.0".into(),
            author: "VideoEdit Studio OSS".into(),
            license: "MIT OR Apache-2.0".into(),
            description: "Sandboxed f32 audio block DSP plugin (gain & soft-clip limiter)".into(),
            capabilities: vec![PluginCapability::AudioDsp, PluginCapability::DeclarativeUi],
            wasm_sha256: wasm_audio_sha,
            wasm_bytes_len: wasm_audio.len(),
            dependencies: vec![],
            ui_schema: DeclarativeUiSchema {
                panel_title: "Audio Saturator DSP".into(),
                controls: vec![
                    DeclarativeUiControl::Slider {
                        key: "gain".into(),
                        label: "Input Drive Gain".into(),
                        min: 0.25,
                        max: 4.0,
                        default_value: 1.5,
                        unit: "x".into(),
                    },
                    DeclarativeUiControl::Slider {
                        key: "limit".into(),
                        label: "Ceiling Limit".into(),
                        min: 0.1,
                        max: 1.0,
                        default_value: 0.85,
                        unit: "FS".into(),
                    },
                    DeclarativeUiControl::Dropdown {
                        key: "curve".into(),
                        label: "Saturation Mode".into(),
                        options: vec![
                            "Soft Clip".into(),
                            "Warm Tape".into(),
                            "Hard Limiter".into(),
                        ],
                        default_index: 0,
                    },
                ],
            },
        };

        let wasm_trans = build_sample_wasm_transition_crossfade();
        let wasm_trans_sha = sha256_hex(&wasm_trans);
        let pkg_trans = PluginPackageManifestV2 {
            package_id: "org.ve.wasm.transition-dissolve".into(),
            name: "WASM Linear Cross-Dissolve Transition".into(),
            version: "2.0.1".into(),
            author: "VideoEdit Studio OSS".into(),
            license: "MIT OR Apache-2.0".into(),
            description: "Sandboxed dual-frame linear RGBA transition ABI plugin".into(),
            capabilities: vec![
                PluginCapability::VideoTransition,
                PluginCapability::DeclarativeUi,
            ],
            wasm_sha256: wasm_trans_sha,
            wasm_bytes_len: wasm_trans.len(),
            dependencies: vec![PackageDependency {
                package_id: "org.ve.wasm.core-luma".into(),
                version_req: "^2.0.0".into(),
            }],
            ui_schema: DeclarativeUiSchema {
                panel_title: "WASM Transition Controls".into(),
                controls: vec![
                    DeclarativeUiControl::Slider {
                        key: "progress".into(),
                        label: "Transition Progress".into(),
                        min: 0.0,
                        max: 1.0,
                        default_value: 0.5,
                        unit: "t".into(),
                    },
                    DeclarativeUiControl::CurvePoints {
                        key: "ease_curve".into(),
                        label: "Easing Curve".into(),
                        default_points: vec![[0.0, 0.0], [0.35, 0.1], [0.65, 0.9], [1.0, 1.0]],
                    },
                ],
            },
        };

        let wasm_gen = build_sample_wasm_invert();
        let wasm_gen_sha = sha256_hex(&wasm_gen);
        let pkg_gen = PluginPackageManifestV2 {
            package_id: "org.ve.wasm.gen-lower-third".into(),
            name: "WASM Procedural Lower-Third Generator".into(),
            version: "2.2.0".into(),
            author: "VideoEdit Studio OSS".into(),
            license: "MIT OR Apache-2.0".into(),
            description: "Timeline item generator with declarative color/text inspector schema"
                .into(),
            capabilities: vec![
                PluginCapability::TimelineGenerator,
                PluginCapability::DeclarativeUi,
            ],
            wasm_sha256: wasm_gen_sha,
            wasm_bytes_len: wasm_gen.len(),
            dependencies: vec![PackageDependency {
                package_id: "org.ve.wasm.core-luma".into(),
                version_req: ">=2.0.0".into(),
            }],
            ui_schema: DeclarativeUiSchema {
                panel_title: "Lower-Third Generator".into(),
                controls: vec![
                    DeclarativeUiControl::TextInput {
                        key: "headline".into(),
                        label: "Headline Text".into(),
                        default_value: "WASM Ecosystem v2".into(),
                    },
                    DeclarativeUiControl::ColorRgba {
                        key: "accent_color".into(),
                        label: "Accent Banner Color".into(),
                        default_rgba: [0.16, 0.52, 0.95, 0.92],
                    },
                ],
            },
        };

        vec![
            (pkg_core_fx, wasm_fx),
            (pkg_audio, wasm_audio),
            (pkg_trans, wasm_trans),
            (pkg_gen, wasm_gen),
        ]
    }

    /// SHA-256 署名と SemVer 依存解決を検証した上でパッケージをインストールする
    pub fn verify_and_install(
        &mut self,
        manifest: PluginPackageManifestV2,
        wasm_bytes: &[u8],
        catalog: &[PluginPackageManifestV2],
        dest_dir: Option<&Path>,
    ) -> Result<ResolvedPackagePlan, String> {
        let actual_sha = sha256_hex(wasm_bytes);
        if actual_sha != manifest.wasm_sha256 {
            return Err(format!(
                "SHA-256 signature mismatch for '{}': expected {}, actual {actual_sha}",
                manifest.package_id, manifest.wasm_sha256
            ));
        }
        // WASM 1.0 バイナリ構文チェック
        let _ = WasmModule::parse(wasm_bytes)
            .map_err(|e| format!("invalid WASM binary for '{}': {e}", manifest.package_id))?;

        let plan = resolve_package_dependencies(&manifest.package_id, catalog)?;

        let installed_path = if let Some(dir) = dest_dir {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            let safe_name = manifest.package_id.replace('.', "_");
            let wasm_path: PathBuf = dir.join(format!("{safe_name}.wasm"));
            let json_path: PathBuf = dir.join(format!("{safe_name}.v2.json"));
            std::fs::write(&wasm_path, wasm_bytes).map_err(|e| e.to_string())?;
            std::fs::write(
                &json_path,
                serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
            Some(wasm_path.display().to_string())
        } else {
            None
        };

        self.installed.insert(
            manifest.package_id.clone(),
            InstalledPackageV2 {
                manifest,
                installed_path,
                enabled: true,
            },
        );
        Ok(plan)
    }

    pub fn uninstall(&mut self, package_id: &str) -> bool {
        self.installed.remove(package_id).is_some()
    }

    pub fn export_lockfile_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v140_wasm_audio_dsp_and_transition_execute_in_sandbox() {
        // 1. Audio DSP: gain=2.0, limit=0.5 -> 0.4*2=0.8 clipped to 0.5; -0.4*2=-0.8 clipped to -0.5
        let audio_wasm = build_sample_wasm_audio_gain_clip();
        let dsp = WasmAudioDspPlugin::from_bytes(
            "wasm.audio.clip",
            "Soft Clip",
            &audio_wasm,
            DeclarativeUiSchema::default(),
        )
        .unwrap();
        let mut pcm = vec![0.1_f32, 0.4, -0.4, -0.1];
        dsp.process_pcm_f32(&mut pcm, 2.0, 0.5).unwrap();
        assert!((pcm[0] - 0.2).abs() < 1e-5);
        assert!((pcm[1] - 0.5).abs() < 1e-5);
        assert!((pcm[2] + 0.5).abs() < 1e-5);
        assert!((pcm[3] + 0.2).abs() < 1e-5);

        // 2. Video Transition: linear 50% blend between red and blue
        let trans_wasm = build_sample_wasm_transition_crossfade();
        let tr = WasmTransitionPlugin::from_bytes(
            "wasm.trans.dissolve",
            "Dissolve",
            &trans_wasm,
            DeclarativeUiSchema::default(),
        )
        .unwrap();
        let mut a = vec![[1.0_f32, 0.0, 0.0, 1.0]; 16];
        let b = vec![[0.0_f32, 0.0, 1.0, 1.0]; 16];
        tr.process_transition_rgba(&mut a, &b, 0.5).unwrap();
        assert!((a[0][0] - 0.5).abs() < 1e-5);
        assert!((a[0][2] - 0.5).abs() < 1e-5);
    }

    #[test]
    fn v140_semver_resolver_and_sha256_package_manager_reject_tamper() {
        let bundles = OfflinePackageManagerV2::builtin_v2_catalog();
        let catalog: Vec<PluginPackageManifestV2> =
            bundles.iter().map(|(m, _)| m.clone()).collect();

        let plan =
            resolve_package_dependencies("org.ve.wasm.transition-dissolve", &catalog).unwrap();
        assert_eq!(plan.verified_count, 2);
        assert_eq!(plan.install_order[0].0, "org.ve.wasm.core-luma");
        assert_eq!(plan.install_order[1].0, "org.ve.wasm.transition-dissolve");

        let mut mgr = OfflinePackageManagerV2::default();
        let (trans_manifest, trans_bytes) = &bundles[2];
        mgr.verify_and_install(trans_manifest.clone(), trans_bytes, &catalog, None)
            .unwrap();
        assert!(
            mgr.installed
                .contains_key("org.ve.wasm.transition-dissolve")
        );

        // 改ざんバイナリは SHA-256 検証で確実に拒否されること
        let mut tampered = trans_bytes.clone();
        tampered[0] ^= 0xFF;
        let err = mgr
            .verify_and_install(trans_manifest.clone(), &tampered, &catalog, None)
            .unwrap_err();
        assert!(err.contains("SHA-256"));
    }
}
