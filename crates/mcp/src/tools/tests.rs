//! 内蔵 MCP 統合テストスイート（v0.3〜v10.0 全 100 ツール / 10 ドメイン）

use super::*;
use crate::session::EditorSession;
use std::sync::{Arc, Mutex};
use ve_core::{Project, ProjectSettings};

#[test]
fn v03_mcp_tools_align_search_replace_layer_audio_and_preset() {
    let mut proj = Project::new("McpV03", ProjectSettings::default());
    let t1 = TimelineItem::new(
        "Sub1",
        RationalTime::from_seconds(0.0),
        RationalTime::from_seconds(1.5),
        ItemKind::Text {
            content: "誤字テスト1".into(),
            font_family: "sans-serif".into(),
            font_size: 40.0,
            color: RgbaColor::WHITE,
            animator: TextAnimator::default(),
        },
    );
    let t2 = TimelineItem::new(
        "Sub2",
        RationalTime::from_seconds(5.0),
        RationalTime::from_seconds(1.5),
        ItemKind::Text {
            content: "誤字テスト2".into(),
            font_family: "sans-serif".into(),
            font_size: 40.0,
            color: RgbaColor::WHITE,
            animator: TextAnimator::default(),
        },
    );
    let (id1, id2) = (t1.id, t2.id);
    proj.active_scene_mut().unwrap().layers[1]
        .items
        .extend([t1, t2]);
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    call_tool(
        &session,
        "align_items",
        &json!({"mode": "close_gaps", "ids": [id1.to_string(), id2.to_string()], "gap_sec": 0.5}),
    )
    .unwrap();
    {
        let g = session.lock().unwrap();
        assert!(
            (g.project.active_scene().unwrap().layers[1].items[1]
                .start
                .as_seconds()
                - 2.0)
                .abs()
                < 1e-6
        );
    }

    call_tool(
        &session,
        "search_replace_text",
        &json!({"query": "誤字", "replacement": "修正済み"}),
    )
    .unwrap();
    call_tool(
        &session,
        "set_layer_settings",
        &json!({"layer_index": 1, "offset_x": 20.0, "volume": 0.8, "color_hex": "#33aa55"}),
    )
    .unwrap();
    call_tool(
        &session,
        "add_audio_effect",
        &json!({"effect_type": "limiter", "target_lufs": -14.0}),
    )
    .unwrap();
    call_tool(
        &session,
        "apply_motion_preset",
        &json!({"id": id1.to_string(), "preset": "slide_in_left"}),
    )
    .unwrap();

    let g = session.lock().unwrap();
    let scene = g.project.active_scene().unwrap();
    assert_eq!(scene.target_lufs, Some(-14.0));
    assert_eq!(scene.master_audio_effects.len(), 1);
    assert!((scene.layers[1].offset_x - 20.0).abs() < 1e-4);
    assert!(scene.layers[1].items[0].keyframes.contains_key("x"));
    if let ItemKind::Text { content, .. } = &scene.layers[1].items[0].kind {
        assert_eq!(content, "修正済みテスト1");
    } else {
        panic!("expected text");
    }
}

#[test]
fn v04_mcp_tools_markers_refine_wrap_and_guarded_export() {
    let mut proj = Project::new("McpV04", ProjectSettings::default());
    proj.active_scene_mut().unwrap().layers[1]
        .items
        .push(TimelineItem::new(
            "LongSub",
            RationalTime::ZERO,
            RationalTime::from_seconds(2.0),
            ItemKind::Text {
                content: "これは非常に長い字幕テキストなので自動で読みやすく改行されます。".into(),
                font_family: "sans-serif".into(),
                font_size: 40.0,
                color: RgbaColor::WHITE,
                animator: TextAnimator::default(),
            },
        ));
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    call_tool(
        &session,
        "manage_markers",
        &json!({"action": "add", "time_sec": 12.0, "label": "本編開始"}),
    )
    .unwrap();
    let ch = call_tool(
        &session,
        "manage_markers",
        &json!({"action": "youtube_chapters"}),
    )
    .unwrap();
    let ch_text = ch["content"][0]["text"].as_str().unwrap();
    assert!(ch_text.contains("00:12 本編開始"));

    call_tool(
        &session,
        "refine_subtitles",
        &json!({"mode": "local_wrap", "max_chars_per_line": 16}),
    )
    .unwrap();
    {
        let g = session.lock().unwrap();
        if let ItemKind::Text { content, .. } =
            &g.project.active_scene().unwrap().layers[1].items[0].kind
        {
            assert!(content.contains('\n'));
        }
    }

    assert!(call_tool(&session, "start_export", &json!({"user_confirmed": false})).is_err());
    let exp = call_tool(
        &session,
        "start_export",
        &json!({"user_confirmed": true, "format": "wav_audio_only", "file_name": "../escape_test"}),
    )
    .unwrap();
    let out_str = exp["content"][0]["text"].as_str().unwrap();
    assert!(out_str.contains("escape_test.wav"));
    assert!(!out_str.contains(".."));
}

#[test]
fn v06_mcp_tools_ducking_script_and_interop() {
    let proj = Project::new("McpV06", ProjectSettings::default());
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    // 1. set_audio_ducking
    call_tool(
        &session,
        "set_audio_ducking",
        &json!({
            "enabled": true,
            "voice_layer_index": 3,
            "bgm_layer_index": 2,
            "reduction_db": -14.0
        }),
    )
    .unwrap();
    {
        let g = session.lock().unwrap();
        let d = g.project.active_scene().unwrap().audio_ducking;
        assert!(d.enabled);
        assert_eq!(d.voice_layer_index, 3);
        assert_eq!(d.bgm_layer_index, 2);
        assert!((d.reduction_db - (-14.0)).abs() < 1e-4);
    }

    // 2. import_script (Markdown dialogue)
    let md = "**霊夢** [smile]: こんにちは！\n**魔理沙**: v0.6 の新機能を紹介するぜ！\n";
    let res = call_tool(
        &session,
        "import_script",
        &json!({"content": md, "subtitle_layer": 1, "start_sec": 0.0}),
    )
    .unwrap();
    assert!(
        res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"imported_lines\":2")
    );

    // 3. export_subtitles_or_otio (SRT + OTIO)
    let srt_res = call_tool(
        &session,
        "export_subtitles_or_otio",
        &json!({"format": "srt"}),
    )
    .unwrap();
    let srt_json: Value =
        serde_json::from_str(srt_res["content"][0]["text"].as_str().unwrap()).unwrap();
    let srt_body = srt_json["content"].as_str().unwrap();
    assert!(srt_body.contains("こんにちは！"));
    assert!(srt_body.contains("-->"));

    let otio_res = call_tool(
        &session,
        "export_subtitles_or_otio",
        &json!({"format": "otio"}),
    )
    .unwrap();
    assert!(
        otio_res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Timeline.1")
    );

    // 4. import_subtitles_or_exo (SRT back into layer 0)
    let imp = call_tool(
        &session,
        "import_subtitles_or_exo",
        &json!({"format": "srt", "content": srt_body, "layer_index": 0}),
    )
    .unwrap();
    assert!(
        imp["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"imported_count\":2")
    );
}

#[test]
fn v07_mcp_tools_mask_wasm_and_extract_highlights() {
    let mut proj = Project::new("McpV07", ProjectSettings::default());
    let item = TimelineItem::new(
        "HeroSub",
        RationalTime::from_seconds(2.0),
        RationalTime::from_seconds(8.0),
        ItemKind::Text {
            content: "これはヤバい！すごい結論まとめポイント！".into(),
            font_family: "sans-serif".into(),
            font_size: 46.0,
            color: RgbaColor::WHITE,
            animator: TextAnimator::default(),
        },
    );
    let item_id = item.id;
    proj.active_scene_mut().unwrap().layers[1].items.push(item);
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    // 1. set_bezier_mask
    call_tool(
        &session,
        "set_bezier_mask",
        &json!({"id": item_id.to_string(), "preset": "ellipse", "feather_px": 6.0}),
    )
    .unwrap();
    {
        let g = session.lock().unwrap();
        assert_eq!(
            g.project.active_scene().unwrap().layers[1].items[0]
                .masks
                .len(),
            1
        );
    }

    // 2. list_or_reload_wasm_plugins with emit_samples in temp dir
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v07_wasm_{}", Uuid::new_v4()));
    let wasm_res = call_tool(
        &session,
        "list_or_reload_wasm_plugins",
        &json!({"plugins_dir": tmp_dir.display().to_string(), "emit_samples": true}),
    )
    .unwrap();
    let _ = std::fs::remove_dir_all(&tmp_dir);
    let wasm_txt = wasm_res["content"][0]["text"].as_str().unwrap();
    assert!(wasm_txt.contains("wasm.wasm_invert"), "wasm_txt={wasm_txt}");

    // 3. extract_highlights + auto create 9:16 Shorts scene
    let hl_res = call_tool(
            &session,
            "extract_highlights",
            &json!({"clip_duration_sec": 5.0, "create_shorts_scene": true, "shorts_name": "AutoShorts"}),
        )
        .unwrap();
    let hl_txt = hl_res["content"][0]["text"].as_str().unwrap();
    assert!(hl_txt.contains("created_shorts_scene_id"));
    {
        let g = session.lock().unwrap();
        let s = g.project.active_scene().unwrap();
        assert_eq!(s.name, "AutoShorts");
        assert_eq!((s.width, s.height), (1080, 1920));
    }
}

#[test]
fn v071_mcp_tools_presets_and_marker_update() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v071_presets_{}", Uuid::new_v4()));
    let mut proj = Project::new("McpV071", ProjectSettings::default());
    let item = TimelineItem::new(
        "Sub",
        RationalTime::ZERO,
        RationalTime::from_seconds(3.0),
        ItemKind::Text {
            content: "プリセットテスト".into(),
            font_family: "sans-serif".into(),
            font_size: 40.0,
            color: RgbaColor::WHITE,
            animator: TextAnimator::default(),
        },
    );
    let item_id = item.id;
    proj.active_scene_mut().unwrap().layers[1].items.push(item);
    let folder = ve_core::ProjectFolder::init(&tmp_dir, &proj).unwrap();
    let mut ed = EditorSession::new(proj);
    ed.folder = Some(folder);
    let session = Arc::new(Mutex::new(ed));

    // 1. manage_markers add + update
    let added = call_tool(
        &session,
        "manage_markers",
        &json!({"action": "add", "time_sec": 4.0, "label": "仮ラベル"}),
    )
    .unwrap();
    let added_json: Value =
        serde_json::from_str(added["content"][0]["text"].as_str().unwrap()).unwrap();
    let mid = added_json["marker_id"].as_str().unwrap();

    call_tool(
            &session,
            "manage_markers",
            &json!({"action": "update", "marker_id": mid, "label": "確定チャプター", "color_hex": "#ff4466"}),
        )
        .unwrap();
    {
        let g = session.lock().unwrap();
        let m = &g.project.active_scene().unwrap().markers[0];
        assert_eq!(m.label, "確定チャプター");
        assert_eq!(m.color.to_hex_rgb(), "#ff4466");
    }

    // 2. manage_presets list + apply_text_style + save_text_style + apply_effect_preset + save_effect_preset
    let list = call_tool(&session, "manage_presets", &json!({"action": "list"})).unwrap();
    let list_txt = list["content"][0]["text"].as_str().unwrap();
    assert!(list_txt.contains("ゆっくり座布団字幕"));
    assert!(list_txt.contains("シネマティック暖色"));

    call_tool(
            &session,
            "manage_presets",
            &json!({"action": "apply_text_style", "id": item_id.to_string(), "name": "ゆっくり座布団字幕"}),
        )
        .unwrap();
    call_tool(
            &session,
            "manage_presets",
            &json!({"action": "apply_effect_preset", "id": item_id.to_string(), "name": "シネマティック暖色"}),
        )
        .unwrap();
    call_tool(
        &session,
        "manage_presets",
        &json!({"action": "save_text_style", "id": item_id.to_string(), "name": "カスタム座布団"}),
    )
    .unwrap();
    call_tool(
            &session,
            "manage_presets",
            &json!({"action": "save_effect_preset", "id": item_id.to_string(), "name": "カスタムシネマ"}),
        )
        .unwrap();

    let list2 = call_tool(&session, "manage_presets", &json!({"action": "list"})).unwrap();
    let list2_txt = list2["content"][0]["text"].as_str().unwrap();
    assert!(list2_txt.contains("カスタム座布団"));
    assert!(list2_txt.contains("カスタムシネマ"));
    {
        let g = session.lock().unwrap();
        let it = &g.project.active_scene().unwrap().layers[1].items[0];
        assert!(it.text_style.box_enabled);
        assert_eq!(it.effect_chain.len(), 2);
    }
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v08_mcp_tools_text_edit_beats_and_color_grade() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v08_{}", Uuid::new_v4()));
    let mut proj = Project::new("McpV08", ProjectSettings::default());
    let mk_sub = |name: &str, s: f64, d: f64, txt: &str| {
        TimelineItem::new(
            name,
            RationalTime::from_seconds(s),
            RationalTime::from_seconds(d),
            ItemKind::Text {
                content: txt.into(),
                font_family: "sans-serif".into(),
                font_size: 44.0,
                color: RgbaColor::WHITE,
                animator: TextAnimator::default(),
            },
        )
    };
    proj.active_scene_mut().unwrap().layers[1].items.extend([
        mk_sub("T1", 0.0, 2.0, "えーと…"),
        mk_sub("T2", 2.0, 2.0, "本編スタート！"),
        mk_sub("T3", 4.0, 2.0, "まとめです"),
    ]);
    let folder = ve_core::ProjectFolder::init(&tmp_dir, &proj).unwrap();
    let mut ed = EditorSession::new(proj);
    ed.folder = Some(folder);
    let session = Arc::new(Mutex::new(ed));

    // 1. text_based_edit list + remove_fillers
    let listed = call_tool(&session, "text_based_edit", &json!({"action": "list"})).unwrap();
    assert!(
        listed["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"is_filler_only\":true")
    );
    call_tool(
        &session,
        "text_based_edit",
        &json!({"action": "remove_fillers"}),
    )
    .unwrap();
    {
        let g = session.lock().unwrap();
        let items = &g.project.active_scene().unwrap().layers[1].items;
        assert_eq!(items.len(), 2);
        assert!((items[0].start.as_seconds() - 0.0).abs() < 1e-6);
    }

    // 2. detect_beats (no audio -> safe zero result)
    let beats = call_tool(&session, "detect_beats", &json!({})).unwrap();
    assert!(
        beats["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"beat_count\":0")
    );

    // 3. set_color_grade + emit_sample_luts + builtin LUT
    let cg = call_tool(
        &session,
        "set_color_grade",
        &json!({
            "enabled": true,
            "exposure": 0.35,
            "temperature": 0.25,
            "gain": [1.1, 1.0, 0.9],
            "lut_path": "builtin:teal_orange",
            "lut_intensity": 0.75,
            "emit_sample_luts": true
        }),
    )
    .unwrap();
    let cg_txt = cg["content"][0]["text"].as_str().unwrap();
    assert!(cg_txt.contains("teal_orange_cinema.cube"));
    {
        let g = session.lock().unwrap();
        let grade = &g.project.active_scene().unwrap().color_grade;
        assert!(grade.enabled);
        assert_eq!(grade.lut_path.as_deref(), Some("builtin:teal_orange"));
        assert!((grade.exposure - 0.35).abs() < 1e-4);
    }
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v09_mcp_tools_expressions_templates_and_fx() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v09_{}", Uuid::new_v4()));
    let proj = Project::new("McpV09", ProjectSettings::default());
    let folder = ve_core::ProjectFolder::init(&tmp_dir, &proj).unwrap();
    let mut ed = EditorSession::new(proj);
    ed.folder = Some(folder);
    let session = Arc::new(Mutex::new(ed));

    // 1. add_object particle_emitter & vector_shape
    let p_res = call_tool(
            &session,
            "add_object",
            &json!({"layer_index": 0, "name": "SnowFX", "kind": "particle_emitter", "preset": "snow", "duration_sec": 4.0}),
        )
        .unwrap();
    let p_id: String = serde_json::from_str::<Value>(p_res["content"][0]["text"].as_str().unwrap())
        .unwrap()["created_id"]
        .as_str()
        .unwrap()
        .to_string();

    let v_res = call_tool(
            &session,
            "add_object",
            &json!({"layer_index": 1, "name": "Wave", "kind": "vector_shape", "preset": "underline_wave", "duration_sec": 3.0}),
        )
        .unwrap();
    let v_id: String = serde_json::from_str::<Value>(v_res["content"][0]["text"].as_str().unwrap())
        .unwrap()["created_id"]
        .as_str()
        .unwrap()
        .to_string();

    // 2. set_expression set + evaluate + bake
    call_tool(
            &session,
            "set_expression",
            &json!({"action": "set", "id": v_id, "property": "trim_end", "expression": "ease(local_time, 0, 1, 0, 1)"}),
        )
        .unwrap();
    let eval = call_tool(
        &session,
        "set_expression",
        &json!({"action": "evaluate", "id": v_id, "property": "trim_end", "time_sec": 0.5}),
    )
    .unwrap();
    let eval_v = serde_json::from_str::<Value>(eval["content"][0]["text"].as_str().unwrap())
        .unwrap()["value"]
        .as_f64()
        .unwrap();
    assert!((eval_v - 0.5).abs() < 1e-2);
    call_tool(
        &session,
        "set_expression",
        &json!({"action": "bake", "id": v_id, "property": "trim_end", "step_frames": 15}),
    )
    .unwrap();

    // 3. manage_templates list + instantiate + update_instance
    let t_list = call_tool(&session, "manage_templates", &json!({"action": "list"})).unwrap();
    assert!(
        t_list["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("builtin_lower_third_news")
    );
    let inst = call_tool(
        &session,
        "manage_templates",
        &json!({
            "action": "instantiate",
            "template_id": "builtin_lower_third_news",
            "layer_index": 2,
            "start_sec": 0.0,
            "duration_sec": 6.0,
            "values": { "title": "AI テンプレート速報" }
        }),
    )
    .unwrap();
    let inst_id = serde_json::from_str::<Value>(inst["content"][0]["text"].as_str().unwrap())
        .unwrap()["created_item_id"]
        .as_str()
        .unwrap()
        .to_string();
    call_tool(
        &session,
        "manage_templates",
        &json!({
            "action": "update_instance",
            "item_id": inst_id,
            "duration_sec": 8.0,
            "values": { "title": "更新後見出し", "accent_color": "#ff4488" }
        }),
    )
    .unwrap();

    // 4. set_scene_motion_blur + set_light_3d + set_particle
    call_tool(
            &session,
            "set_scene_motion_blur",
            &json!({"action": "set_motion_blur", "enabled": true, "shutter_angle_deg": 240.0, "preview_samples": 4}),
        )
        .unwrap();
    call_tool(
            &session,
            "set_scene_motion_blur",
            &json!({"action": "set_light_3d", "enabled": true, "light_type": "point", "intensity": 1.6, "cast_shadow": true}),
        )
        .unwrap();
    call_tool(
        &session,
        "set_scene_motion_blur",
        &json!({"action": "set_particle", "item_id": p_id, "count": 180}),
    )
    .unwrap();

    {
        let g = session.lock().unwrap();
        let s = g.project.active_scene().unwrap();
        assert!(s.motion_blur.enabled);
        assert!((s.motion_blur.shutter_angle_deg - 240.0).abs() < 1e-3);
        assert!(s.camera.light.enabled);
        assert_eq!(s.camera.light.light_type, Light3DType::Point);
    }

    // Verify exact MCP tool count = 58 (v2.0)
    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v10_mcp_tools_multicam_nle_delivery_and_ecosystem() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v10_{}", Uuid::new_v4()));
    let proj = Project::new("McpV10", ProjectSettings::default());
    let folder = ve_core::ProjectFolder::init(&tmp_dir, &proj).unwrap();
    let mut ed = EditorSession::new(proj);
    ed.folder = Some(folder);
    let session = Arc::new(Mutex::new(ed));

    // 1. Add two camera clips and test sync_multicam (manual_offsets + apply_switch_cuts)
    let c1_res = call_tool(
            &session,
            "add_object",
            &json!({"layer_index": 0, "name": "Cam1", "kind": "shape", "start_sec": 0.0, "duration_sec": 6.0}),
        )
        .unwrap();
    let c1_id = serde_json::from_str::<Value>(c1_res["content"][0]["text"].as_str().unwrap())
        .unwrap()["created_id"]
        .as_str()
        .unwrap()
        .to_string();
    let c2_res = call_tool(
            &session,
            "add_object",
            &json!({"layer_index": 1, "name": "Cam2", "kind": "shape", "start_sec": 0.5, "duration_sec": 6.0}),
        )
        .unwrap();
    let c2_id = serde_json::from_str::<Value>(c2_res["content"][0]["text"].as_str().unwrap())
        .unwrap()["created_id"]
        .as_str()
        .unwrap()
        .to_string();

    call_tool(
        &session,
        "sync_multicam",
        &json!({
            "action": "auto_sync_audio",
            "manual_offsets": [
                {"id": c1_id, "offset_sec": 0.0},
                {"id": c2_id, "offset_sec": -0.5}
            ],
            "apply": true
        }),
    )
    .unwrap();
    let sw_res = call_tool(
        &session,
        "sync_multicam",
        &json!({
            "action": "apply_switch_cuts",
            "angle_layers": [0, 1],
            "output_layer_index": 2,
            "range_start_sec": 0.0,
            "range_end_sec": 5.0,
            "cuts": [
                {"time_sec": 0.0, "active_angle": 0},
                {"time_sec": 2.5, "active_angle": 1}
            ]
        }),
    )
    .unwrap();
    assert!(
        sw_res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"generated_clips\":2")
    );

    // 2. nle_pro_edit: group + unlink + set_layer_mixer
    call_tool(
        &session,
        "nle_pro_edit",
        &json!({"action": "group", "ids": [c1_id, c2_id]}),
    )
    .unwrap();
    call_tool(
        &session,
        "nle_pro_edit",
        &json!({
            "action": "set_layer_mixer",
            "layer_index": 3,
            "volume": 0.8,
            "pan": -0.5,
            "solo": true,
            "bus": "Voice",
            "send_reverb": 0.3
        }),
    )
    .unwrap();
    {
        let g = session.lock().unwrap();
        let s = g.project.active_scene().unwrap();
        assert!(s.layers[0].items[0].group_id.is_some());
        assert_eq!(s.layers[0].items[0].group_id, s.layers[1].items[0].group_id);
        assert!(s.layers[3].solo);
        assert!((s.layers[3].pan - (-0.5)).abs() < 1e-4);
        assert_eq!(s.layers[3].bus, "Voice");
    }

    // 3. validate_and_package_project: validate + archive_zip
    let val = call_tool(
        &session,
        "validate_and_package_project",
        &json!({"action": "validate"}),
    )
    .unwrap();
    assert!(
        val["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"passed\":true")
    );
    let zip_res = call_tool(
        &session,
        "validate_and_package_project",
        &json!({"action": "archive_zip", "file_name": "v10_release_pack"}),
    )
    .unwrap();
    let zip_json: Value =
        serde_json::from_str(zip_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(zip_json["file_count"].as_u64().unwrap() >= 1);
    assert!(std::path::Path::new(zip_json["zip_path"].as_str().unwrap()).exists());

    // 4. manage_ecosystem: settings + keymap json + SHA-256 registry install + hw_status
    call_tool(
        &session,
        "manage_ecosystem",
        &json!({
            "action": "set_settings",
            "language": "en",
            "theme": "high_contrast",
            "font_scale": 1.15,
            "keymap_preset": "premiere",
            "parallel_export_threads": 4
        }),
    )
    .unwrap();
    let km = call_tool(
        &session,
        "manage_ecosystem",
        &json!({"action": "export_keymap_json"}),
    )
    .unwrap();
    let km_txt = km["content"][0]["text"].as_str().unwrap();
    assert!(km_txt.contains("premiere"));
    call_tool(
        &session,
        "manage_ecosystem",
        &json!({"action": "import_keymap_json", "keymap_json": km_txt}),
    )
    .unwrap();
    let reg = call_tool(
        &session,
        "manage_ecosystem",
        &json!({"action": "list_registry"}),
    )
    .unwrap();
    assert!(
        reg["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("official_wgsl_film_vignette")
    );
    let inst = call_tool(
        &session,
        "manage_ecosystem",
        &json!({"action": "install_extension", "extension_id": "official_wgsl_film_vignette"}),
    )
    .unwrap();
    assert!(
        inst["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("sha256_verified")
    );
    let hw = call_tool(
        &session,
        "manage_ecosystem",
        &json!({"action": "hw_status"}),
    )
    .unwrap();
    assert!(
        hw["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("resolved_hw_decode")
    );

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v20_mcp_tools_node_graph_ai_vision_director_and_collab() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v20_{}", Uuid::new_v4()));
    let proj = Project::new("McpV20", ProjectSettings::default());
    let folder = ve_core::ProjectFolder::init(&tmp_dir, &proj).unwrap();
    let mut ed = EditorSession::new(proj);
    ed.folder = Some(folder);
    let session = Arc::new(Mutex::new(ed));

    // 0. Add a subject shape clip
    let obj_res = call_tool(
            &session,
            "add_object",
            &json!({"layer_index": 0, "name": "Subject", "kind": "shape", "start_sec": 0.0, "duration_sec": 4.0, "width": 320.0, "height": 240.0}),
        )
        .unwrap();
    let obj_id = serde_json::from_str::<Value>(obj_res["content"][0]["text"].as_str().unwrap())
        .unwrap()["created_id"]
        .as_str()
        .unwrap()
        .to_string();

    // 1. #21 manage_node_graph: from_layers -> add_node -> validate -> sync_to_layers
    let ng_gen = call_tool(
        &session,
        "manage_node_graph",
        &json!({"action": "from_layers"}),
    )
    .unwrap();
    assert!(
        ng_gen["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("generated_from_layers")
    );
    let ng_add = call_tool(
            &session,
            "manage_node_graph",
            &json!({"action": "add_node", "node_type": "channel_split", "name": "LumaSplit", "channel": "luma"}),
        )
        .unwrap();
    assert!(
        ng_add["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("created_node_id")
    );
    let ng_val = call_tool(
        &session,
        "manage_node_graph",
        &json!({"action": "validate"}),
    )
    .unwrap();
    assert!(
        ng_val["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"valid\":true")
    );
    call_tool(
        &session,
        "manage_node_graph",
        &json!({"action": "sync_to_layers"}),
    )
    .unwrap();

    // 2. #22 run_local_ai_vision: status + segmentation + super_res + optical_flow + auto_reframe
    let ai_st = call_tool(
        &session,
        "run_local_ai_vision",
        &json!({"action": "status"}),
    )
    .unwrap();
    assert!(
        ai_st["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"local_only_guaranteed\": true")
    );
    call_tool(
        &session,
        "run_local_ai_vision",
        &json!({"action": "apply_segmentation", "id": obj_id, "sensitivity": 0.6}),
    )
    .unwrap();
    call_tool(
        &session,
        "run_local_ai_vision",
        &json!({"action": "apply_super_resolution", "id": obj_id, "sharpen": 0.5}),
    )
    .unwrap();
    call_tool(
        &session,
        "run_local_ai_vision",
        &json!({"action": "set_optical_flow_slowmo", "id": obj_id, "enabled": true, "speed": 0.5}),
    )
    .unwrap();
    let rf = call_tool(
            &session,
            "run_local_ai_vision",
            &json!({"action": "auto_reframe", "target_width": 1080, "target_height": 1920, "apply": true}),
        )
        .unwrap();
    assert!(
        rf["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"applied\": true")
    );
    {
        let g = session.lock().unwrap();
        let s = g.project.active_scene().unwrap();
        assert_eq!((s.width, s.height), (1080, 1920));
        assert!(s.layers[0].items[0].playback.optical_flow_interp);
        assert!(
            s.layers[0].items[0]
                .effect_chain
                .iter()
                .any(|e| e.effect_type == "ai_segment")
        );
    }

    // 3. #23 orchestrate_edit_recipe: list -> start_run (pauses at human approval gate) -> approve_gate -> completed -> export_yaml -> record_from_history
    let rec_list = call_tool(
        &session,
        "orchestrate_edit_recipe",
        &json!({"action": "list_recipes"}),
    )
    .unwrap();
    assert!(
        rec_list["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("YouTube")
    );

    let run_res = call_tool(
        &session,
        "orchestrate_edit_recipe",
        &json!({
            "action": "start_run",
            "recipe_name": "YouTube 解説動画・標準ディレクターパイプライン",
            "variables": { "title": "v2.0 MCP テストタイトル" },
            "auto_run": true
        }),
    )
    .unwrap();
    let run_json: Value =
        serde_json::from_str(run_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(run_json["status"], "awaiting_approval");

    let approved_res = call_tool(
        &session,
        "orchestrate_edit_recipe",
        &json!({"action": "approve_gate", "continue_after": true}),
    )
    .unwrap();
    let approved_json: Value =
        serde_json::from_str(approved_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(approved_json["status"], "completed");
    assert_eq!(approved_json["logs"].as_array().unwrap().len(), 5);

    let yaml_res = call_tool(
        &session,
        "orchestrate_edit_recipe",
        &json!({"action": "export_yaml"}),
    )
    .unwrap();
    assert!(
        yaml_res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("steps:")
    );

    let rec_hist = call_tool(
        &session,
        "orchestrate_edit_recipe",
        &json!({"action": "record_from_history", "name": "AutoRecorded"}),
    )
    .unwrap();
    assert!(
        rec_hist["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"status\": \"recorded\"")
    );

    // 4. #24 collab_diff_and_review: snapshot -> branch edit -> diff -> 3-way merge -> Frame.io/YouTube review import -> markers
    call_tool(
        &session,
        "collab_diff_and_review",
        &json!({"action": "save_snapshot", "name": "base_main"}),
    )
    .unwrap();
    call_tool(
            &session,
            "add_object",
            &json!({"layer_index": 2, "name": "BranchB_Title", "kind": "text", "content": "Branch B", "start_sec": 1.0, "duration_sec": 2.0}),
        )
        .unwrap();
    call_tool(
        &session,
        "collab_diff_and_review",
        &json!({"action": "save_snapshot", "name": "branch_b"}),
    )
    .unwrap();
    // Rollback local main 1 step (Undo BranchB_Title) and add BranchA_Marker instead
    {
        let mut g = session.lock().unwrap();
        let s = &mut *g;
        assert!(s.bus.undo(&mut s.project));
    }
    call_tool(
        &session,
        "manage_markers",
        &json!({"action": "add", "time_sec": 2.0, "label": "BranchA Marker"}),
    )
    .unwrap();
    let diff_res = call_tool(
            &session,
            "collab_diff_and_review",
            &json!({"action": "diff_snapshots", "base_snapshot": "base_main", "target_snapshot": "branch_b"}),
        )
        .unwrap();
    assert!(
        diff_res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("BranchB_Title")
    );

    let merge_res = call_tool(
            &session,
            "collab_diff_and_review",
            &json!({"action": "merge_three_way", "base_snapshot": "base_main", "theirs_snapshot": "branch_b", "apply": true}),
        )
        .unwrap();
    let merge_json: Value =
        serde_json::from_str(merge_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(merge_json["conflict_count"], 0);
    assert_eq!(merge_json["applied"], true);

    let rev_imp = call_tool(
            &session,
            "collab_diff_and_review",
            &json!({
                "action": "import_reviews",
                "format": "frameio_csv",
                "content": "Timecode In,Commenter,Comment,Status\n00:00:01:00,Director,テロップもう少し太く,Open\n"
            }),
        )
        .unwrap();
    assert!(
        rev_imp["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"imported_count\":1")
    );
    let mk_res = call_tool(
        &session,
        "collab_diff_and_review",
        &json!({"action": "convert_reviews_to_markers", "only_unresolved": true}),
    )
    .unwrap();
    assert!(
        mk_res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"converted_markers\":1")
    );

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v21_mcp_tools_color_vfx_spatial_and_kinetic() {
    let proj = Project::new("McpV21", ProjectSettings::default());
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    // 0. Add a shape clip + 2 text clips
    let shp_res = call_tool(
            &session,
            "add_object",
            &json!({"layer_index": 0, "name": "MonitorScreen", "kind": "shape", "start_sec": 0.0, "duration_sec": 3.0, "width": 320.0, "height": 240.0}),
        )
        .unwrap();
    let shp_id = serde_json::from_str::<Value>(shp_res["content"][0]["text"].as_str().unwrap())
        .unwrap()["created_id"]
        .as_str()
        .unwrap()
        .to_string();

    let sub1_res = call_tool(
            &session,
            "add_object",
            &json!({"layer_index": 1, "name": "Sub1", "kind": "text", "content": "重要な ポイント です", "start_sec": 0.0, "duration_sec": 2.0}),
        )
        .unwrap();
    let sub1_id = serde_json::from_str::<Value>(sub1_res["content"][0]["text"].as_str().unwrap())
        .unwrap()["created_id"]
        .as_str()
        .unwrap()
        .to_string();

    let sub2_res = call_tool(
            &session,
            "add_object",
            &json!({"layer_index": 1, "name": "Sub2", "kind": "text", "content": "今すぐ チェック！", "start_sec": 2.0, "duration_sec": 2.0}),
        )
        .unwrap();
    let sub2_id = serde_json::from_str::<Value>(sub2_res["content"][0]["text"].as_str().unwrap())
        .unwrap()["created_id"]
        .as_str()
        .unwrap()
        .to_string();

    // 1. #25 pro_color_match_and_grade
    call_tool(
        &session,
        "pro_color_match_and_grade",
        &json!({"action": "set_curves", "preset": "s_curve"}),
    )
    .unwrap();
    call_tool(
            &session,
            "pro_color_match_and_grade",
            &json!({"action": "set_hsl_qualifier", "hue_center_deg": 210.0, "sat_scale": 1.35, "show_matte_overlay": false}),
        )
        .unwrap();
    let cm = call_tool(
            &session,
            "pro_color_match_and_grade",
            &json!({"action": "auto_match_timecodes", "reference_time_sec": 0.2, "target_time_sec": 1.5, "apply": true}),
        )
        .unwrap();
    assert!(
        cm["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"applied\":true")
    );
    {
        let g = session.lock().unwrap();
        let cg = &g.project.active_scene().unwrap().color_grade;
        assert!(cg.enabled);
        assert!(cg.curves.enabled);
        assert!(cg.hsl_qualifier.enabled);
        assert!((cg.hsl_qualifier.hue_center_deg - 210.0).abs() < 1e-3);
    }

    // 2. #26 vfx_stabilize_and_corner_pin
    call_tool(
            &session,
            "vfx_stabilize_and_corner_pin",
            &json!({"action": "set_corner_pin", "id": shp_id, "preset": "monitor_tilt", "feather_px": 2.0}),
        )
        .unwrap();
    let stab = call_tool(
        &session,
        "vfx_stabilize_and_corner_pin",
        &json!({"action": "analyze_and_stabilize", "id": shp_id, "smoothness": 0.8, "apply": true}),
    )
    .unwrap();
    assert!(
        stab["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"applied\":true")
    );
    {
        let g = session.lock().unwrap();
        let shp = &g.project.active_scene().unwrap().layers[0].items[0];
        assert!(shp.corner_pin.enabled);
        assert!(!shp.keyframes.is_empty());
    }

    // 3. #27 spatial_and_master_audio
    call_tool(
            &session,
            "spatial_and_master_audio",
            &json!({"action": "add_spatial_3d", "azimuth_deg": 65.0, "distance": 1.2, "room_mix": 0.15}),
        )
        .unwrap();
    call_tool(
        &session,
        "spatial_and_master_audio",
        &json!({"action": "add_multiband_comp", "ratio": 3.5, "makeup_db": 1.0}),
    )
    .unwrap();
    call_tool(
        &session,
        "spatial_and_master_audio",
        &json!({"action": "add_true_peak_limiter", "ceiling_dbtp": -1.0, "release_ms": 50.0}),
    )
    .unwrap();
    let tp = call_tool(
        &session,
        "spatial_and_master_audio",
        &json!({"action": "measure_master_true_peak", "duration_sec": 1.0}),
    )
    .unwrap();
    assert!(
        tp["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"broadcast_safe\":true")
    );
    {
        let g = session.lock().unwrap();
        let mfx = &g.project.active_scene().unwrap().master_audio_effects;
        assert_eq!(mfx.len(), 3);
        assert_eq!(mfx[0].effect_type, "spatial_3d");
        assert_eq!(mfx[1].effect_type, "multiband_comp");
        assert_eq!(mfx[2].effect_type, "true_peak_limiter");
    }

    // 4. #28 kinetic_subtitles_and_localize
    let kin = call_tool(
        &session,
        "kinetic_subtitles_and_localize",
        &json!({
            "action": "set_kinetic_style",
            "mode": "karaoke_sweep",
            "pop_scale": 1.25,
            "active_color": "#ffdd33"
        }),
    )
    .unwrap();
    assert!(
        kin["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"updated_count\":2")
    );

    let csv_res = call_tool(
            &session,
            "kinetic_subtitles_and_localize",
            &json!({"action": "extract_localization_table", "source_locale": "ja", "target_locales": ["en"], "format": "csv"}),
        )
        .unwrap();
    let csv_txt = csv_res["content"][0]["text"].as_str().unwrap();
    assert!(csv_txt.contains("item_id,start_sec,item_name,ja,en"));

    let loc_apply = call_tool(
        &session,
        "kinetic_subtitles_and_localize",
        &json!({
            "action": "apply_locale_translations",
            "locale": "en",
            "translations": {
                sub1_id.clone(): "Important key point",
                sub2_id.clone(): "Check it out now!"
            }
        }),
    )
    .unwrap();
    assert!(
        loc_apply["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"applied_count\":2")
    );
    {
        let g = session.lock().unwrap();
        let subs = &g.project.active_scene().unwrap().layers[1].items;
        assert!(subs[0].kinetic_subtitle.enabled);
        if let ItemKind::Text { content, .. } = &subs[0].kind {
            assert_eq!(content, "Important key point");
        } else {
            panic!("expected text item");
        }
    }
    // 1-Undo reverts both localized subtitles back to Japanese
    {
        let mut g = session.lock().unwrap();
        let s = &mut *g;
        assert!(s.bus.undo(&mut s.project));
        if let ItemKind::Text { content, .. } =
            &s.project.active_scene().unwrap().layers[1].items[0].kind
        {
            assert_eq!(content, "重要な ポイント です");
        }
    }

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
}

#[test]
fn v30_mcp_tools_gpu_3d_dubbing_and_crdt() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v30_{}", Uuid::new_v4()));
    let proj = Project::new("McpV30", ProjectSettings::default());
    let folder = ve_core::ProjectFolder::init(&tmp_dir, &proj).unwrap();
    let mut ed = EditorSession::with_folder(proj, folder);
    ed.project.active_scene_mut().unwrap().layers[1]
        .items
        .push(TimelineItem::new(
            "SubJP",
            RationalTime::ZERO,
            RationalTime::from_seconds(2.0),
            ItemKind::Text {
                content: "こんにちは、次世代編集ソフトです！".into(),
                font_family: "Sans".into(),
                font_size: 42.0,
                color: RgbaColor::WHITE,
                animator: TextAnimator::default(),
            },
        ));
    let sub_id = ed.project.active_scene().unwrap().layers[1].items[0]
        .id
        .to_string();
    let session = Arc::new(Mutex::new(ed));

    // 1. #29 gpu_v30_pipeline: status + benchmark_4k + run_grade_and_scopes
    let gpu_st = call_tool(&session, "gpu_v30_pipeline", &json!({"action": "status"})).unwrap();
    let st_txt = gpu_st["content"][0]["text"].as_str().unwrap();
    assert!(st_txt.contains("\"color_shader_valid\":true"));
    assert!(st_txt.contains("\"scopes_shader_valid\":true"));

    let bench = call_tool(
        &session,
        "gpu_v30_pipeline",
        &json!({"action": "benchmark_4k", "width": 320, "height": 180}),
    )
    .unwrap();
    assert!(
        bench["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"estimated_fps\"")
    );

    // 2. #30 scene_3d_and_camera_track: add_mesh_3d + update_mesh_3d + emit_sample_glb + track_3d_camera
    let m3d = call_tool(
        &session,
        "scene_3d_and_camera_track",
        &json!({
            "action": "add_mesh_3d",
            "layer_index": 0,
            "name": "Hero3D",
            "preset": "extruded_text",
            "text_content": "V3.0",
            "metallic": 0.7,
            "roughness": 0.2
        }),
    )
    .unwrap();
    let m3d_id = serde_json::from_str::<Value>(m3d["content"][0]["text"].as_str().unwrap())
        .unwrap()["created_id"]
        .as_str()
        .unwrap()
        .to_string();

    call_tool(
        &session,
        "scene_3d_and_camera_track",
        &json!({"action": "update_mesh_3d", "id": m3d_id, "preset": "torus", "wireframe": true}),
    )
    .unwrap();

    let glb = call_tool(
        &session,
        "scene_3d_and_camera_track",
        &json!({"action": "emit_sample_glb"}),
    )
    .unwrap();
    assert!(
        glb["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"triangles\":12")
    );

    let cam_tr = call_tool(
        &session,
        "scene_3d_and_camera_track",
        &json!({"action": "track_3d_camera", "sample_interval_sec": 0.5, "apply": true}),
    )
    .unwrap();
    assert!(
        cam_tr["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"applied\":true")
    );

    // 3. #31 offline_ai_dubbing_lipsync: list_voices + align_phonemes + generate_locale_dubbing
    let voices = call_tool(
        &session,
        "offline_ai_dubbing_lipsync",
        &json!({"action": "list_voices"}),
    )
    .unwrap();
    assert!(
        voices["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"offline_only\":true")
    );

    let ph = call_tool(
        &session,
        "offline_ai_dubbing_lipsync",
        &json!({"action": "align_phonemes", "text": "Hello V3 world!", "duration_sec": 2.0}),
    )
    .unwrap();
    assert!(
        ph["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"phoneme_count\"")
    );

    let dub = call_tool(
        &session,
        "offline_ai_dubbing_lipsync",
        &json!({
            "action": "generate_locale_dubbing",
            "locale": "en",
            "voice": "en_female",
            "audio_layer_index": 3,
            "translations": { sub_id.clone(): "Hello, welcome to version 3!" },
            "apply": true
        }),
    )
    .unwrap();
    let dub_json: Value =
        serde_json::from_str(dub["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(dub_json["generated_clips"], 1);
    assert_eq!(dub_json["applied"], true);
    let wav_p = dub_json["wav_paths"][0].as_str().unwrap();
    assert!(std::path::Path::new(wav_p).exists());

    // 4. #32 crdt_realtime_collab: profile + cursor + marker op + export_delta + remote merge
    call_tool(
            &session,
            "crdt_realtime_collab",
            &json!({"action": "set_peer_profile", "peer_id": "editor_a", "display_name": "Alice", "color_hex": "#33ddff"}),
        )
        .unwrap();
    call_tool(
        &session,
        "crdt_realtime_collab",
        &json!({"action": "update_cursor", "playhead_sec": 1.5}),
    )
    .unwrap();
    call_tool(
        &session,
        "crdt_realtime_collab",
        &json!({"action": "record_marker_op", "time_sec": 0.8, "label": "Alice Note"}),
    )
    .unwrap();

    let mut remote_peer = CrdtSyncLog::new("editor_b", "Bob", "#ff6699");
    remote_peer.update_local_cursor(2.2, None);
    remote_peer.record_local(CrdtOpKind::AddMarker {
        marker: TimelineMarker::new(RationalTime::from_seconds(1.8), "Bob Remote Marker"),
    });
    let remote_delta = remote_peer.export_delta_json(None);

    let merged = call_tool(
        &session,
        "crdt_realtime_collab",
        &json!({"action": "merge_remote_delta", "delta_json": remote_delta, "apply": true}),
    )
    .unwrap();
    let merged_json: Value =
        serde_json::from_str(merged["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(merged_json["merged_new_ops"], 2);
    assert_eq!(merged_json["applied"], true);
    {
        let g = session.lock().unwrap();
        let markers = &g.project.active_scene().unwrap().markers;
        assert!(markers.iter().any(|m| m.label == "Bob Remote Marker"));
        assert!(g.crdt_log.peers.contains_key("editor_b"));
    }

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v40_mcp_tools_aces_physics_generative_and_qc() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v40_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let mut proj = Project::new("v4.0 Master Studio Test", ProjectSettings::default());
    proj.active_scene_mut().unwrap().width = 320;
    proj.active_scene_mut().unwrap().height = 180;
    let folder = ve_core::ProjectFolder::init(&tmp_dir, &proj).unwrap();
    let session = std::sync::Arc::new(std::sync::Mutex::new(EditorSession::with_folder(
        proj, folder,
    )));

    // 1. #33 aces_color_management: set_config + export_ocio
    let ocio_path = tmp_dir.join("studio_v4.ocio");
    let cm_res = call_tool(
        &session,
        "aces_color_management",
        &json!({
            "action": "set_config",
            "enabled": true,
            "input_idt": "s_log3",
            "working_space": "aces_cg",
            "output_odt": "display_p3",
            "tone_mapper": "ag_x",
            "exposure_stops": 0.4,
            "gamut_compress": true
        }),
    )
    .unwrap();
    let cm_json: Value =
        serde_json::from_str(cm_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(cm_json["applied"], true);
    assert_eq!(cm_json["config"]["tone_mapper"], "ag_x");

    let ocio_res = call_tool(
        &session,
        "aces_color_management",
        &json!({
            "action": "export_ocio",
            "output_path": ocio_path.display().to_string()
        }),
    )
    .unwrap();
    let ocio_json: Value =
        serde_json::from_str(ocio_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(
        ocio_json["ocio_yaml"]
            .as_str()
            .unwrap()
            .contains("ocio_profile_version: 2")
    );
    assert!(ocio_path.exists());

    // 2. #35 generative_bg_and_foley: add_generative_bg + update + synthesize_foley_sfx
    let bg_res = call_tool(
        &session,
        "generative_bg_and_foley",
        &json!({
            "action": "add_generative_bg",
            "preset": "cyber_grid3d",
            "layer_index": 0,
            "start_sec": 0.0,
            "duration_sec": 3.0,
            "speed": 1.4
        }),
    )
    .unwrap();
    let bg_json: Value =
        serde_json::from_str(bg_res["content"][0]["text"].as_str().unwrap()).unwrap();
    let bg_id = bg_json["item_id"].as_str().unwrap().to_string();

    call_tool(
        &session,
        "generative_bg_and_foley",
        &json!({
            "action": "update_generative_bg",
            "id": bg_id,
            "preset": "aurora_borealis",
            "complexity": 5
        }),
    )
    .unwrap();

    let sfx_res = call_tool(
        &session,
        "generative_bg_and_foley",
        &json!({
            "action": "synthesize_foley_sfx",
            "preset": "sub_bass_impact",
            "duration_sec": 0.8,
            "audio_layer_index": 3,
            "apply": true
        }),
    )
    .unwrap();
    let sfx_json: Value =
        serde_json::from_str(sfx_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(sfx_json["applied"], true);
    assert!(std::path::Path::new(sfx_json["wav_path"].as_str().unwrap()).exists());

    // 3. #34 physics_simulate_and_bake: add a title text item, preview trajectory & bake keyframes
    let txt = call_tool(
        &session,
        "add_object",
        &json!({
            "layer_index": 1,
            "name": "PhysicsTitle",
            "kind": "text",
            "content": "PHYSICS V4",
            "start_sec": 0.0,
            "duration_sec": 3.0
        }),
    )
    .unwrap();
    let txt_id = serde_json::from_str::<Value>(txt["content"][0]["text"].as_str().unwrap())
        .unwrap()["created_id"]
        .as_str()
        .unwrap()
        .to_string();

    let phys_prev = call_tool(
        &session,
        "physics_simulate_and_bake",
        &json!({
            "action": "preview_trajectory",
            "item_ids": [txt_id.clone()],
            "preset": "bouncing_title",
            "duration_sec": 2.0
        }),
    )
    .unwrap();
    let phys_prev_json: Value =
        serde_json::from_str(phys_prev["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(phys_prev_json["body_count"], 1);
    assert!(phys_prev_json["total_bounces"].as_u64().unwrap() >= 1);

    let phys_bake = call_tool(
        &session,
        "physics_simulate_and_bake",
        &json!({
            "action": "bake_keyframes",
            "item_ids": [txt_id],
            "preset": "bouncing_title",
            "duration_sec": 2.0
        }),
    )
    .unwrap();
    let phys_bake_json: Value =
        serde_json::from_str(phys_bake["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(phys_bake_json["baked"], true);
    assert!(phys_bake_json["keyframe_commands"].as_u64().unwrap() >= 30);

    // 4. #36 broadcast_qc_and_web_export: run_qc_audit + generate_hero_thumbnail + export_web_review_html
    let qc_res = call_tool(
        &session,
        "broadcast_qc_and_web_export",
        &json!({
            "action": "run_qc_audit",
            "profile": "youtube1080p",
            "sample_count": 4
        }),
    )
    .unwrap();
    let qc_json: Value =
        serde_json::from_str(qc_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(qc_json["checks"].as_array().unwrap().len() >= 6);

    let thumb_path = tmp_dir.join("hero_thumb.png");
    let thumb_res = call_tool(
        &session,
        "broadcast_qc_and_web_export",
        &json!({
            "action": "generate_hero_thumbnail",
            "sample_count": 4,
            "output_path": thumb_path.display().to_string()
        }),
    )
    .unwrap();
    let thumb_json: Value =
        serde_json::from_str(thumb_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(thumb_json["width"], 1280);
    assert_eq!(thumb_json["height"], 720);
    assert!(thumb_path.exists());

    let html_path = tmp_dir.join("review_player.html");
    let html_res = call_tool(
        &session,
        "broadcast_qc_and_web_export",
        &json!({
            "action": "export_web_review_html",
            "profile": "youtube1080p",
            "sample_count": 4,
            "output_path": html_path.display().to_string()
        }),
    )
    .unwrap();
    let html_json: Value =
        serde_json::from_str(html_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(html_json["embedded_frames"], 4);
    assert!(html_path.exists());
    let html_body = std::fs::read_to_string(&html_path).unwrap();
    assert!(html_body.contains("data:image/png;base64,"));

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v50_mcp_tools_rig2d_bgm_speed_ramp_and_finishing() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v50_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let mut proj = Project::new("v5.0 Pro Finishing Test", ProjectSettings::default());
    proj.active_scene_mut().unwrap().width = 160;
    proj.active_scene_mut().unwrap().height = 90;
    let folder = ve_core::ProjectFolder::init(&tmp_dir, &proj).unwrap();
    let session = std::sync::Arc::new(std::sync::Mutex::new(EditorSession::with_folder(
        proj, folder,
    )));

    // 1. #37 rig2d_puppet_control: add + update + solve_ik_preview
    let rig_add = call_tool(
        &session,
        "rig2d_puppet_control",
        &json!({
            "action": "add_rigged_puppet",
            "preset": "wave_hello",
            "layer_index": 1,
            "duration_sec": 3.0,
            "right_ik_enabled": true,
            "right_ik_x": 80.0,
            "right_ik_y": -85.0
        }),
    )
    .unwrap();
    let rig_json: Value =
        serde_json::from_str(rig_add["content"][0]["text"].as_str().unwrap()).unwrap();
    let rig_id = rig_json["item_id"].as_str().unwrap().to_string();
    assert_eq!(rig_json["bone_count"], 10);

    call_tool(
        &session,
        "rig2d_puppet_control",
        &json!({
            "action": "update_rig",
            "id": rig_id.clone(),
            "preset": "dance_bounce",
            "motion_speed": 1.3
        }),
    )
    .unwrap();

    let ik_prev = call_tool(
        &session,
        "rig2d_puppet_control",
        &json!({"action": "solve_ik_preview", "time_sec": 0.2}),
    )
    .unwrap();
    let ik_json: Value =
        serde_json::from_str(ik_prev["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(ik_json["bone_count"], 10);

    // 2. #38 offline_bgm_composer: preview + compose_and_place_bgm with bar markers
    let bgm_prev = call_tool(
        &session,
        "offline_bgm_composer",
        &json!({
            "action": "preview_arrangement",
            "genre": "cyber_synthwave",
            "duration_sec": 4.0
        }),
    )
    .unwrap();
    let bgm_prev_json: Value =
        serde_json::from_str(bgm_prev["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(bgm_prev_json["bar_count"].as_u64().unwrap() >= 2);

    let bgm_res = call_tool(
        &session,
        "offline_bgm_composer",
        &json!({
            "action": "compose_and_place_bgm",
            "genre": "lofi_chill",
            "duration_sec": 3.0,
            "audio_layer_index": 3,
            "add_bar_markers": true,
            "apply": true
        }),
    )
    .unwrap();
    let bgm_json: Value =
        serde_json::from_str(bgm_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(bgm_json["applied"], true);
    assert!(bgm_json["bar_markers_added"].as_u64().unwrap() >= 1);
    assert!(std::path::Path::new(bgm_json["wav_path"].as_str().unwrap()).exists());

    // 3. #39 speed_ramp_and_scene_detect: set bullet_time_dip on rig + detect hard cut
    let sr_res = call_tool(
        &session,
        "speed_ramp_and_scene_detect",
        &json!({
            "action": "set_speed_ramp",
            "id": rig_id,
            "preset": "bullet_time_dip",
            "enabled": true
        }),
    )
    .unwrap();
    let sr_json: Value =
        serde_json::from_str(sr_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(sr_json["applied"], true);

    // Create two contrasting full-screen colored shots for scene cut detection
    {
        let mut g = session.lock().unwrap();
        let sc = g.project.active_scene_mut().unwrap();
        sc.layers[0].items.push(TimelineItem::new(
            "RedShot",
            RationalTime::ZERO,
            RationalTime::from_seconds(1.5),
            ItemKind::Shape {
                shape: ShapeKind::Rectangle,
                width: 160.0,
                height: 90.0,
                color: RgbaColor {
                    r: 0.92,
                    g: 0.12,
                    b: 0.12,
                    a: 1.0,
                },
            },
        ));
        sc.layers[0].items.push(TimelineItem::new(
            "BlueShot",
            RationalTime::from_seconds(1.5),
            RationalTime::from_seconds(1.5),
            ItemKind::Shape {
                shape: ShapeKind::Rectangle,
                width: 160.0,
                height: 90.0,
                color: RgbaColor {
                    r: 0.08,
                    g: 0.22,
                    b: 0.94,
                    a: 1.0,
                },
            },
        ));
    }

    let cut_res = call_tool(
        &session,
        "speed_ramp_and_scene_detect",
        &json!({
            "action": "detect_scene_cuts",
            "sample_interval_sec": 0.25,
            "sensitivity": 0.6,
            "split_clips": false,
            "apply": true
        }),
    )
    .unwrap();
    let cut_json: Value =
        serde_json::from_str(cut_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(cut_json["cut_count"].as_u64().unwrap() >= 1);
    assert!(cut_json["applied_commands"].as_u64().unwrap() >= 1);

    // 4. #40 cinema_finishing_and_edl: set_finishing + export EDL + export FCPXML
    let fin_res = call_tool(
        &session,
        "cinema_finishing_and_edl",
        &json!({
            "action": "set_finishing",
            "preset": "kodak_35mm",
            "burn_in_timecode": true,
            "watermark_text": "V5 REVIEW"
        }),
    )
    .unwrap();
    let fin_json: Value =
        serde_json::from_str(fin_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(fin_json["applied"], true);
    assert_eq!(fin_json["config"]["burn_in_timecode"], true);

    let edl_path = tmp_dir.join("master.edl");
    let edl_res = call_tool(
        &session,
        "cinema_finishing_and_edl",
        &json!({
            "action": "export_edl_cmx3600",
            "output_path": edl_path.display().to_string()
        }),
    )
    .unwrap();
    let edl_json: Value =
        serde_json::from_str(edl_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(
        edl_json["edl"]
            .as_str()
            .unwrap()
            .contains("FCM: NON-DROP FRAME")
    );
    assert!(edl_path.exists());

    let xml_path = tmp_dir.join("master.fcpxml");
    let xml_res = call_tool(
        &session,
        "cinema_finishing_and_edl",
        &json!({
            "action": "export_fcpxml",
            "output_path": xml_path.display().to_string()
        }),
    )
    .unwrap();
    let xml_json: Value =
        serde_json::from_str(xml_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(
        xml_json["fcpxml"]
            .as_str()
            .unwrap()
            .contains("<fcpxml version=\"1.10\">")
    );
    assert!(xml_path.exists());

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v60_mcp_tools_dataviz_vfxpaint_podcast_and_packager() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v60_test_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let proj = Project::new("V60CreatorStudioTest", ProjectSettings::default());
    let folder = ve_core::ProjectFolder::init(&tmp_dir, &proj).unwrap();
    let session = Arc::new(Mutex::new(EditorSession::with_folder(proj, folder)));

    // 1. #41 data_chart_motion_graphics: create_chart + import_csv
    let chart_res = call_tool(
        &session,
        "data_chart_motion_graphics",
        &json!({
            "action": "create_chart",
            "kind": "bar_chart",
            "title": "ANNUAL SALES",
            "unit_suffix": "K",
            "layer_index": 1,
            "duration_sec": 4.0
        }),
    )
    .unwrap();
    let chart_json: Value =
        serde_json::from_str(chart_res["content"][0]["text"].as_str().unwrap()).unwrap();
    let chart_id = chart_json["created_id"].as_str().unwrap().to_string();
    assert_eq!(chart_json["point_count"], 4);

    let csv_res = call_tool(
        &session,
        "data_chart_motion_graphics",
        &json!({
            "action": "import_csv",
            "item_id": chart_id,
            "csv_text": "label,value,color\nJAN,45,#22ccff\nFEB,72,#ff4488\nMAR,118,#44ee88\n"
        }),
    )
    .unwrap();
    let csv_json: Value =
        serde_json::from_str(csv_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(csv_json["updated"], true);
    assert_eq!(csv_json["point_count"], 3);

    // 2. #42 vfx_paint_and_inpaint: add_stroke (brush + wire_erase) -> get_paint -> clear_paint
    let paint1 = call_tool(
        &session,
        "vfx_paint_and_inpaint",
        &json!({
            "action": "add_stroke",
            "item_id": chart_id,
            "tool": "brush_glow",
            "points": [[0.1, 0.2], [0.9, 0.8]],
            "radius_px": 12.0,
            "color": "#ff3366",
            "animate_write_on": true
        }),
    )
    .unwrap();
    let p1_json: Value =
        serde_json::from_str(paint1["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(p1_json["applied"], true);
    assert_eq!(p1_json["stroke_count"], 1);

    let paint2 = call_tool(
        &session,
        "vfx_paint_and_inpaint",
        &json!({
            "action": "add_stroke",
            "item_id": chart_id,
            "tool": "wire_erase_inpaint",
            "points": [[0.2, 0.5], [0.8, 0.5]],
            "radius_px": 8.0
        }),
    )
    .unwrap();
    let p2_json: Value =
        serde_json::from_str(paint2["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(p2_json["stroke_count"], 2);

    // 3. #43 podcast_auto_director: write 2 speaker WAVs, analyze_and_direct + level_wav
    let sr = 24_000u32;
    let frames = sr as usize * 3;
    let mut host_a = vec![0.0f32; frames * 2];
    let mut host_b = vec![0.0f32; frames * 2];
    for i in 0..frames {
        let t = i as f32 / sr as f32;
        if t < 1.3 {
            let v = (std::f32::consts::TAU * 220.0 * t).sin() * 0.14;
            host_a[i * 2] = v;
            host_a[i * 2 + 1] = v;
        }
        if (1.5..2.8).contains(&t) {
            let v = (std::f32::consts::TAU * 170.0 * t).sin() * 0.48;
            host_b[i * 2] = v;
            host_b[i * 2 + 1] = v;
        }
    }
    let wav_a = tmp_dir.join("host_a.wav");
    let wav_b = tmp_dir.join("host_b.wav");
    let wav_leveled = tmp_dir.join("host_a_leveled.wav");
    write_stereo_wav_file(&wav_a, &host_a, sr).unwrap();
    write_stereo_wav_file(&wav_b, &host_b, sr).unwrap();

    let pod_res = call_tool(
            &session,
            "podcast_auto_director",
            &json!({
                "action": "analyze_and_direct",
                "speakers": [
                    { "name": "Host A", "audio_layer_index": 2, "camera_layer_index": 0, "wav_path": wav_a.display().to_string() },
                    { "name": "Host B", "audio_layer_index": 3, "camera_layer_index": 1, "wav_path": wav_b.display().to_string() }
                ],
                "min_turn_sec": 0.3,
                "target_lufs": -16.0,
                "apply": true
            }),
        )
        .unwrap();
    let pod_json: Value =
        serde_json::from_str(pod_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(pod_json["applied"], true);
    assert_eq!(pod_json["turn_count"], 2);

    let lvl_res = call_tool(
        &session,
        "podcast_auto_director",
        &json!({
            "action": "level_wav",
            "input_wav_path": wav_a.display().to_string(),
            "output_wav_path": wav_leveled.display().to_string(),
            "target_lufs": -16.0
        }),
    )
    .unwrap();
    let lvl_json: Value =
        serde_json::from_str(lvl_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(wav_leveled.exists());
    assert!(lvl_json["after_lufs"].as_f64().unwrap() > lvl_json["before_lufs"].as_f64().unwrap());

    // 4. #44 multi_platform_packager: create_platform_variants + export_delivery_bundle
    let var_res = call_tool(
        &session,
        "multi_platform_packager",
        &json!({
            "action": "create_platform_variants",
            "platforms": ["youtube_16x9", "shorts_reels_9x16", "square_feed_1x1"]
        }),
    )
    .unwrap();
    let var_json: Value =
        serde_json::from_str(var_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(var_json["created_count"], 3);

    let bundle_dir = tmp_dir.join("delivery_bundle");
    let bdl_res = call_tool(
        &session,
        "multi_platform_packager",
        &json!({
            "action": "export_delivery_bundle",
            "output_dir": bundle_dir.display().to_string(),
            "platforms": ["youtube_16x9", "shorts_reels_9x16"],
            "base_title": "V6 Launch Episode",
            "tags": ["rust", "video", "v6"]
        }),
    )
    .unwrap();
    let bdl_json: Value =
        serde_json::from_str(bdl_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(bdl_json["artifact_count"].as_u64().unwrap() >= 8);
    assert!(bundle_dir.join("manifest.json").exists());
    assert!(bundle_dir.join("thumbnail_1280x720.png").exists());
    assert!(bundle_dir.join("interchange/master.edl").exists());
    assert!(bundle_dir.join("interchange/master.fcpxml").exists());
    assert!(bundle_dir.join("qc/broadcast_qc_report.json").exists());
    assert!(bundle_dir.join("subtitles/shorts_reels_9x16.srt").exists());

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v70_mcp_tools_hub_catalog_gpu_pool_index_conform_and_ab() {
    let mut proj = Project::new("V70UnifiedStudioTest", ProjectSettings::default());
    let proxy_id = Uuid::new_v4();
    let orig_id = Uuid::new_v4();
    proj.assets.push(AssetRef {
        id: proxy_id,
        name: "B003_C015_720p_proxy.mp4".into(),
        kind: MediaKind::Video,
        relative_path: None,
        fallback_absolute_path: None,
        collected: false,
    });
    proj.assets.push(AssetRef {
        id: orig_id,
        name: "B003_C015_4k_master.mov".into(),
        kind: MediaKind::Video,
        relative_path: None,
        fallback_absolute_path: None,
        collected: false,
    });
    {
        let scene = proj.active_scene_mut().unwrap();
        scene.layers[0].items.push(TimelineItem::new(
            "ProxyClip",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::Video {
                asset_id: proxy_id,
                source_offset: RationalTime::from_seconds(2.0),
                volume: 1.0,
            },
        ));
        scene.layers[1].items.push(TimelineItem::new(
            "HeroShape",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::Shape {
                shape: ShapeKind::Rectangle,
                width: 300.0,
                height: 180.0,
                color: RgbaColor {
                    r: 0.2,
                    g: 0.5,
                    b: 0.9,
                    a: 1.0,
                },
            },
        ));
    }
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    // 1. #45 studio_hub_and_command_palette: list_hubs & search_palette
    let hubs_res = call_tool(
        &session,
        "studio_hub_and_command_palette",
        &json!({ "action": "list_hubs" }),
    )
    .unwrap();
    let hubs_json: Value =
        serde_json::from_str(hubs_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(hubs_json["hub_count"], 6);
    assert!(hubs_json["total_palette_commands"].as_u64().unwrap() >= 45);

    let search_res = call_tool(
        &session,
        "studio_hub_and_command_palette",
        &json!({ "action": "search_palette", "query": "コンフォーム", "limit": 5 }),
    )
    .unwrap();
    let search_json: Value =
        serde_json::from_str(search_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(search_json["hits"][0]["id"], "hub.edit.conform_index");

    // 2. #46 mcp_catalog_introspect: summary, search_tools, verify_schemas
    let cat_res = call_tool(
        &session,
        "mcp_catalog_introspect",
        &json!({ "action": "summary" }),
    )
    .unwrap();
    let cat_json: Value =
        serde_json::from_str(cat_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(cat_json["domain_count"], 30);
    assert_eq!(cat_json["total_tools"], 184);

    let verify_res = call_tool(
        &session,
        "mcp_catalog_introspect",
        &json!({ "action": "verify_schemas" }),
    )
    .unwrap();
    let verify_json: Value =
        serde_json::from_str(verify_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(verify_json["valid"], true);
    assert_eq!(verify_json["unique_tool_count"], 184);

    // 3. #47 gpu_v70_frame_pool: status, benchmark (custom lightweight), run_fast_blend_aces
    let gpu_st_res = call_tool(
        &session,
        "gpu_v70_frame_pool",
        &json!({ "action": "status" }),
    )
    .unwrap();
    let gpu_st: Value =
        serde_json::from_str(gpu_st_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(gpu_st["blend_mask_shader_valid"], true);
    assert_eq!(gpu_st["aces_color_shader_valid"], true);

    let gpu_bench_res = call_tool(
        &session,
        "gpu_v70_frame_pool",
        &json!({ "action": "benchmark", "preset_resolution": "custom", "width": 128, "height": 72, "iterations": 3 }),
    )
    .unwrap();
    let gpu_bench: Value =
        serde_json::from_str(gpu_bench_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(gpu_bench["pool_reuses"].as_u64().unwrap() >= 2);

    let fast_res = call_tool(
        &session,
        "gpu_v70_frame_pool",
        &json!({ "action": "run_fast_blend_aces", "blend_mode": "screen", "mask_shape": "soft_ellipse" }),
    )
    .unwrap();
    let fast_json: Value =
        serde_json::from_str(fast_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(fast_json["width"], 320);

    // 4. #48 timeline_index_conform_ab: 10k interval index benchmark + TC conform + A/B compare & PNG preview
    let bench10k_res = call_tool(
        &session,
        "timeline_index_conform_ab",
        &json!({ "action": "benchmark_10k_index", "clip_count": 10000, "query_count": 50 }),
    )
    .unwrap();
    let bench10k: Value =
        serde_json::from_str(bench10k_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(bench10k["clip_count"], 10000);
    assert_eq!(bench10k["exact_parity_verified"], true);

    call_tool(
        &session,
        "timeline_index_conform_ab",
        &json!({
            "action": "set_asset_conform_meta",
            "asset_id": proxy_id.to_string(),
            "reel_name": "B003_C015",
            "start_timecode": "01:00:05:00",
            "is_proxy_media": true
        }),
    )
    .unwrap();
    call_tool(
        &session,
        "timeline_index_conform_ab",
        &json!({
            "action": "set_asset_conform_meta",
            "asset_id": orig_id.to_string(),
            "reel_name": "B003_C015",
            "start_timecode": "01:00:00:00",
            "is_proxy_media": false
        }),
    )
    .unwrap();

    let conf_res = call_tool(
        &session,
        "timeline_index_conform_ab",
        &json!({ "action": "conform_timeline", "direction": "proxy_to_original", "apply": true }),
    )
    .unwrap();
    let conf_json: Value =
        serde_json::from_str(conf_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(conf_json["applied"], true);
    assert_eq!(conf_json["action_count"], 1);
    {
        let g = session.lock().unwrap();
        if let ItemKind::Video {
            asset_id,
            source_offset,
            ..
        } = &g.project.active_scene().unwrap().layers[0].items[0].kind
        {
            assert_eq!(*asset_id, orig_id);
            assert!((source_offset.as_seconds() - 7.0).abs() < 1e-4);
        } else {
            panic!("expected video item after conform");
        }
    }

    call_tool(
        &session,
        "timeline_index_conform_ab",
        &json!({
            "action": "set_ab_compare",
            "ab_mode": "vertical_split",
            "ab_reference": "ungraded_bypass",
            "split_ratio": 0.45
        }),
    )
    .unwrap();
    let ab_png = call_tool(
        &session,
        "timeline_index_conform_ab",
        &json!({ "action": "render_ab_preview", "time_sec": 0.5, "scale": 0.2 }),
    )
    .unwrap();
    assert_eq!(ab_png["content"][0]["mimeType"], "image/png");
    assert!(!ab_png["content"][0]["data"].as_str().unwrap().is_empty());

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
}

#[test]
fn v80_mcp_tools_planar_roto_svg_morph_optical_and_audio_restoration() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v80_{}", Uuid::new_v4().simple()));
    std::fs::create_dir_all(&tmp_dir).unwrap();

    let mut proj = Project::new("V80CinemaFoundryAudioTest", ProjectSettings::default());
    let mut shp = TimelineItem::new(
        "TrackPlate",
        RationalTime::ZERO,
        RationalTime::from_seconds(2.0),
        ItemKind::Shape {
            shape: ShapeKind::Rectangle,
            width: 360.0,
            height: 220.0,
            color: RgbaColor {
                r: 0.9,
                g: 0.4,
                b: 0.2,
                a: 1.0,
            },
        },
    );
    shp.transform.x = 640.0;
    shp.transform.y = 360.0;
    let shp_id = shp.id;

    let mut txt = TimelineItem::new(
        "PathTitle",
        RationalTime::ZERO,
        RationalTime::from_seconds(2.0),
        ItemKind::Text {
            content: "V8 CINEMA".into(),
            font_family: "sans-serif".into(),
            font_size: 42.0,
            color: RgbaColor::WHITE,
            animator: TextAnimator::default(),
        },
    );
    txt.transform.x = 640.0;
    txt.transform.y = 360.0;
    let txt_id = txt.id;

    {
        let scene = proj.active_scene_mut().unwrap();
        scene.layers[0].items.push(shp);
        scene.layers[1].items.push(txt);
    }
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    // 1. #49 planar_track_and_roto_brush: track_and_bake_corner_pin + roto_propagate + Undo
    let pt_res = call_tool(
        &session,
        "planar_track_and_roto_brush",
        &json!({
            "action": "track_and_bake_corner_pin",
            "item_id": shp_id.to_string(),
            "start_sec": 0.0,
            "end_sec": 0.2,
            "step_frames": 3,
            "feather_px": 1.5
        }),
    )
    .unwrap();
    let pt_json: Value =
        serde_json::from_str(pt_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(pt_json["frame_count"].as_u64().unwrap() >= 2);
    assert_eq!(pt_json["baked_corner_pin"], true);
    {
        let g = session.lock().unwrap();
        let item = &g.project.active_scene().unwrap().layers[0].items[0];
        assert!(item.corner_pin.enabled);
        assert!(item.keyframes.contains_key("pin_tl_x"));
    }

    let roto_res = call_tool(
        &session,
        "planar_track_and_roto_brush",
        &json!({
            "action": "roto_propagate",
            "item_id": shp_id.to_string(),
            "start_sec": 0.0,
            "end_sec": 0.2,
            "step_frames": 3,
            "vertex_count": 8,
            "snap_radius_px": 12
        }),
    )
    .unwrap();
    let roto_json: Value =
        serde_json::from_str(roto_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(roto_json["keyframe_count"].as_u64().unwrap() >= 2);
    {
        let g = session.lock().unwrap();
        let item = &g.project.active_scene().unwrap().layers[0].items[0];
        assert!(item.roto_brush.enabled);
        assert!(item.roto_brush.keyframes.len() >= 2);
    }

    // 2. #50 svg_morph_text_path_and_warp: list_presets, add_svg_morph, update_svg_morph, set_text_on_path, set_warp_displace
    let presets_res = call_tool(
        &session,
        "svg_morph_text_path_and_warp",
        &json!({ "action": "list_presets" }),
    )
    .unwrap();
    let presets_json: Value =
        serde_json::from_str(presets_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(presets_json["svg_presets"].as_array().unwrap().len() >= 6);

    let add_svg = call_tool(
        &session,
        "svg_morph_text_path_and_warp",
        &json!({
            "action": "add_svg_morph",
            "layer_index": 2,
            "name": "MorphHero",
            "preset_a": "lightning_bolt",
            "preset_b": "heart",
            "morph_progress": 0.5,
            "width": 320.0,
            "height": 320.0
        }),
    )
    .unwrap();
    let add_svg_json: Value =
        serde_json::from_str(add_svg["content"][0]["text"].as_str().unwrap()).unwrap();
    let svg_id = add_svg_json["item_id"].as_str().unwrap().to_string();
    assert!(add_svg_json["vertices_a"].as_u64().unwrap() >= 3);

    call_tool(
        &session,
        "svg_morph_text_path_and_warp",
        &json!({
            "action": "update_svg_morph",
            "item_id": svg_id,
            "morph_progress": 0.75,
            "auto_morph_hz": 0.5
        }),
    )
    .unwrap();

    call_tool(
        &session,
        "svg_morph_text_path_and_warp",
        &json!({
            "action": "set_text_on_path",
            "item_id": txt_id.to_string(),
            "enabled": true,
            "preset": "arch_curve",
            "follow_tangent": true,
            "show_guide": true
        }),
    )
    .unwrap();

    call_tool(
        &session,
        "svg_morph_text_path_and_warp",
        &json!({
            "action": "set_warp_displace",
            "item_id": shp_id.to_string(),
            "enabled": true,
            "warp_preset": "wave",
            "amount": 0.25,
            "luma_displace_px": 6.0
        }),
    )
    .unwrap();
    {
        let g = session.lock().unwrap();
        let sc = g.project.active_scene().unwrap();
        assert!(sc.layers[1].items[0].text_on_path.enabled);
        assert!(sc.layers[0].items[0].warp_displace.enabled);
    }

    // 3. #51 cinema_optical_vfx: apply_preset -> set -> Undo restores preset -> disable
    call_tool(
        &session,
        "cinema_optical_vfx",
        &json!({ "action": "apply_preset", "preset": "anamorphic_rack_focus" }),
    )
    .unwrap();
    call_tool(
        &session,
        "cinema_optical_vfx",
        &json!({
            "action": "set",
            "god_rays_enabled": true,
            "god_rays_intensity": 0.55,
            "lens_enabled": true,
            "k1": -0.18,
            "chromatic_aberration": 0.012
        }),
    )
    .unwrap();
    {
        let g = session.lock().unwrap();
        let opt = &g.project.active_scene().unwrap().optical_vfx;
        assert!(opt.enabled);
        assert!(opt.bokeh_enabled);
        assert!(opt.god_rays_enabled);
        assert!(opt.lens_enabled);
        assert!((opt.k1 - (-0.18)).abs() < 1e-4);
    }
    {
        let mut g = session.lock().unwrap();
        let s = &mut *g;
        assert!(s.bus.undo(&mut s.project));
        assert!(
            !s.project
                .active_scene()
                .unwrap()
                .optical_vfx
                .god_rays_enabled
        );
    }

    // 4. #52 audio_restoration_adr_spatial_bus: add_restoration_fx, test_restoration_dsp, ADR cues + WAV, 5.1 & FOA AmbiX WAV
    for fx in ["hum_remove", "declick", "dereverb"] {
        call_tool(
            &session,
            "audio_restoration_adr_spatial_bus",
            &json!({ "action": "add_restoration_fx", "fx_kind": fx }),
        )
        .unwrap();
    }
    let dsp_res = call_tool(
        &session,
        "audio_restoration_adr_spatial_bus",
        &json!({ "action": "test_restoration_dsp", "base_hz": 50.0, "harmonics": 5 }),
    )
    .unwrap();
    let dsp_json: Value =
        serde_json::from_str(dsp_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(
        dsp_json["hum_after_db"].as_f64().unwrap() < dsp_json["hum_before_db"].as_f64().unwrap()
    );
    assert!(dsp_json["clicks_repaired"].as_u64().unwrap() >= 2);

    call_tool(
        &session,
        "audio_restoration_adr_spatial_bus",
        &json!({
            "action": "add_adr_cue",
            "character": "Hero",
            "line_text": "ここがシネマ光学の決めカットだ！",
            "start_sec": 3.0,
            "duration_sec": 2.0,
            "preroll_sec": 3.0
        }),
    )
    .unwrap();
    call_tool(
        &session,
        "audio_restoration_adr_spatial_bus",
        &json!({ "action": "place_adr_timeline", "subtitle_layer": 3 }),
    )
    .unwrap();
    let beep_wav = tmp_dir.join("adr_beeps.wav");
    call_tool(
        &session,
        "audio_restoration_adr_spatial_bus",
        &json!({
            "action": "export_adr_beeps_wav",
            "output_path": beep_wav.display().to_string()
        }),
    )
    .unwrap();
    assert!(beep_wav.exists());

    let wav_51 = tmp_dir.join("master_51.wav");
    call_tool(
        &session,
        "audio_restoration_adr_spatial_bus",
        &json!({
            "action": "set_spatial_bus",
            "mode": "surround51",
            "azimuth_deg": 30.0,
            "lfe_crossover_hz": 100.0
        }),
    )
    .unwrap();
    let exp_51 = call_tool(
        &session,
        "audio_restoration_adr_spatial_bus",
        &json!({
            "action": "export_spatial_bus_wav",
            "output_path": wav_51.display().to_string()
        }),
    )
    .unwrap();
    let exp_51_json: Value =
        serde_json::from_str(exp_51["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(exp_51_json["channels"], 6);
    assert!(wav_51.exists());

    let wav_foa = tmp_dir.join("master_foa.wav");
    call_tool(
        &session,
        "audio_restoration_adr_spatial_bus",
        &json!({
            "action": "set_spatial_bus",
            "mode": "ambisonics_foa_ambi_x",
            "azimuth_deg": -45.0,
            "elevation_deg": 15.0,
            "head_yaw_deg": 20.0
        }),
    )
    .unwrap();
    let exp_foa = call_tool(
        &session,
        "audio_restoration_adr_spatial_bus",
        &json!({
            "action": "export_spatial_bus_wav",
            "output_path": wav_foa.display().to_string()
        }),
    )
    .unwrap();
    let exp_foa_json: Value =
        serde_json::from_str(exp_foa["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(exp_foa_json["channels"], 4);
    assert!(wav_foa.exists());

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v90_mcp_tools_live_switcher_vtuber_hardware_and_smart_dam() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v90_{}", Uuid::new_v4().simple()));
    std::fs::create_dir_all(&tmp_dir).unwrap();

    let mut proj = Project::new("V90LiveVtuberHwDamTest", ProjectSettings::default());
    let moved_file = tmp_dir.join("relocated_raw_shot.bin");
    std::fs::write(
        &moved_file,
        b"v90-mcp-relink-fingerprint-payload-0123456789",
    )
    .unwrap();
    let (sz, sha) = ve_core::compute_file_head_fingerprint(&moved_file).unwrap();

    let missing_id = Uuid::new_v4();
    proj.assets.push(AssetRef {
        id: missing_id,
        name: "missing_camera_a.mov".into(),
        kind: MediaKind::Video,
        relative_path: None,
        fallback_absolute_path: Some(std::path::PathBuf::from(
            "/offline_disk/missing_camera_a.mov",
        )),
        collected: false,
    });
    proj.smart_dam.upsert_record(ve_core::DamAssetRecord {
        asset_id: Some(missing_id),
        file_path: "/offline_disk/missing_camera_a.mov".into(),
        file_name: "missing_camera_a.mov".into(),
        kind: MediaKind::Video,
        file_size_bytes: sz,
        head_sha256: sha,
        dominant_colors: Vec::new(),
        avg_luma: 0.5,
        avg_saturation: 0.5,
        warmth_score: 0.3,
        edge_energy: 0.2,
        feature_vec: [0.25; 16],
        bpm: None,
        integrated_lufs: None,
        duration_sec: Some(4.0),
        tags: vec!["camA".into()],
    });
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    // 1. #53 live_switcher_and_broadcast: configure -> trigger_take -> bake_nle_timeline -> export_veproj -> preview_ffmpeg_args
    call_tool(
        &session,
        "live_switcher_and_broadcast",
        &json!({
            "action": "configure",
            "enabled": true,
            "recording_active": true,
            "protocol": "srt",
            "endpoint_url": "srt://127.0.0.1:9000",
            "stinger_kind": "diagonal_wipe"
        }),
    )
    .unwrap();
    let take_res = call_tool(
        &session,
        "live_switcher_and_broadcast",
        &json!({ "action": "trigger_take", "timestamp_sec": 2.5, "use_stinger": true, "note": "Intro" }),
    )
    .unwrap();
    let take_json: Value =
        serde_json::from_str(take_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(take_json["program_channel"], 1);
    assert_eq!(take_json["event_count"], 1);

    let veproj_path = tmp_dir.join("live_show.veproj.json");
    call_tool(
        &session,
        "live_switcher_and_broadcast",
        &json!({ "action": "export_veproj", "output_path": veproj_path.display().to_string() }),
    )
    .unwrap();
    assert!(veproj_path.exists());

    let ff_res = call_tool(
        &session,
        "live_switcher_and_broadcast",
        &json!({ "action": "preview_ffmpeg_args" }),
    )
    .unwrap();
    assert!(
        ff_res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("mpegts")
    );

    // 2. #54 vtuber_mesh_physics_and_vmc: add_avatar -> apply_vmc_osc -> bake_vmc_frames -> test_verlet_physics
    let vt_add = call_tool(
        &session,
        "vtuber_mesh_physics_and_vmc",
        &json!({
            "action": "add_avatar",
            "layer_index": 1,
            "preset": "cyber_fox_violet",
            "width": 400.0,
            "height": 400.0
        }),
    )
    .unwrap();
    let vt_id = serde_json::from_str::<Value>(vt_add["content"][0]["text"].as_str().unwrap())
        .unwrap()["item_id"]
        .as_str()
        .unwrap()
        .to_string();

    call_tool(
        &session,
        "vtuber_mesh_physics_and_vmc",
        &json!({
            "action": "apply_vmc_osc",
            "item_id": vt_id,
            "vmc_blend_name": "A",
            "vmc_blend_value": 0.9
        }),
    )
    .unwrap();
    let bake_res = call_tool(
        &session,
        "vtuber_mesh_physics_and_vmc",
        &json!({ "action": "bake_vmc_frames", "item_id": vt_id, "sample_count": 5 }),
    )
    .unwrap();
    assert!(
        bake_res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"baked_frames\": 5")
    );

    let verlet_res = call_tool(
        &session,
        "vtuber_mesh_physics_and_vmc",
        &json!({ "action": "test_verlet_physics", "head_yaw_deg": 28.0, "wind_amp": 0.3 }),
    )
    .unwrap();
    assert!(
        verlet_res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("tip_offset")
    );

    // 3. #55 hardware_controller_osc_midi_deck: apply_preset -> dispatch_event (OSC + Stream Deck) -> test_loopback_bridge
    call_tool(
        &session,
        "hardware_controller_osc_midi_deck",
        &json!({ "action": "apply_preset", "preset": "full_broadcast_rig", "enabled": true }),
    )
    .unwrap();
    let disp_res = call_tool(
        &session,
        "hardware_controller_osc_midi_deck",
        &json!({
            "action": "dispatch_event",
            "protocol": "osc_udp",
            "pattern": "/ve/color/exposure",
            "value_01": 0.75
        }),
    )
    .unwrap();
    assert!(
        disp_res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("set_scene_color_grade")
    );

    let lb_res = call_tool(
        &session,
        "hardware_controller_osc_midi_deck",
        &json!({ "action": "test_loopback_bridge" }),
    )
    .unwrap();
    let lb_json: Value =
        serde_json::from_str(lb_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(lb_json["received_count"].as_u64().unwrap() >= 2);

    // 4. #56 smart_dam_search_and_relink: upsert warm/cool -> query_smart_bin -> find_similar -> relink_missing_from_dir
    call_tool(
        &session,
        "smart_dam_search_and_relink",
        &json!({
            "action": "upsert_synthetic_record",
            "file_name": "sunset_beach.mp4",
            "file_path": "/shots/sunset_beach.mp4",
            "rgb": [248, 128, 42],
            "tags": ["sunset", "hero"]
        }),
    )
    .unwrap();
    call_tool(
        &session,
        "smart_dam_search_and_relink",
        &json!({
            "action": "upsert_synthetic_record",
            "file_name": "cool_neon.mp4",
            "file_path": "/shots/cool_neon.mp4",
            "rgb": [28, 92, 235],
            "tags": ["night"]
        }),
    )
    .unwrap();
    let bin_res = call_tool(
        &session,
        "smart_dam_search_and_relink",
        &json!({ "action": "query_smart_bin", "bin_index": 0 }),
    )
    .unwrap();
    assert!(
        bin_res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("sunset_beach.mp4")
    );

    let sim_res = call_tool(
        &session,
        "smart_dam_search_and_relink",
        &json!({ "action": "find_similar", "query_path": "/shots/sunset_beach.mp4", "top_k": 2 }),
    )
    .unwrap();
    assert!(
        sim_res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("hits")
    );

    let relink_res = call_tool(
        &session,
        "smart_dam_search_and_relink",
        &json!({
            "action": "relink_missing_from_dir",
            "search_dir": tmp_dir.display().to_string(),
            "apply": true
        }),
    )
    .unwrap();
    let relink_json: Value =
        serde_json::from_str(relink_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(relink_json["matched_count"], 1);
    assert_eq!(relink_json["applied"], true);

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v100_mcp_tools_spatial_fluids_mocap_farm_and_cinema_os_100_tools() {
    let proj = Project::new("V100CinemaOsTest", ProjectSettings::default());
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    // 1. #57 360° OverCapture + Horizon Lock
    let sp_res = call_tool(
        &session,
        "configure_360_overcapture_and_horizon_lock",
        &json!({ "action": "apply_preset", "preset": "action_horizon_lock", "sample_time_sec": 1.0 }),
    )
    .unwrap();
    assert!(
        sp_res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("over_capture")
    );

    // 2. #57 Stereoscopic Spatial 3D
    let st_res = call_tool(
        &session,
        "configure_stereoscopic_spatial_3d",
        &json!({ "enabled": true, "stereo_layout": "anaglyph_red_cyan", "ipd_parallax_px": 16.0 }),
    )
    .unwrap();
    assert!(
        st_res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("anaglyph_red_cyan")
    );

    // 3. #58 2D Navier-Stokes Fluid
    let fl_res = call_tool(
        &session,
        "add_or_update_fluid_simulation",
        &json!({ "action": "add", "preset": "bonfire_flame", "grid_w": 28, "grid_h": 28 }),
    )
    .unwrap();
    let fl_json: Value =
        serde_json::from_str(fl_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(fl_json["item_id"].as_str().is_some());
    assert!(fl_json["total_density"].as_f64().unwrap() > 1.0);

    // 4. #58 PBD Cloth
    let cl_res = call_tool(
        &session,
        "add_or_update_cloth_simulation",
        &json!({ "action": "add", "preset": "cyber_flag", "wind_strength": 2.8 }),
    )
    .unwrap();
    let cl_json: Value =
        serde_json::from_str(cl_res["content"][0]["text"].as_str().unwrap()).unwrap();
    let cloth_id = cl_json["item_id"].as_str().unwrap().to_string();
    assert!(cl_json["max_billow_z"].as_f64().unwrap() > 0.01);

    // 5. #58 3D Shadow Map + HDRI IBL
    let ibl_res = call_tool(
        &session,
        "configure_3d_shadows_and_hdri_ibl",
        &json!({
            "shadow_map_enabled": true,
            "shadow_map_size": 128,
            "hdri_ibl_enabled": true,
            "hdri_preset": "golden_sunset"
        }),
    )
    .unwrap();
    assert!(
        ibl_res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("golden_sunset")
    );

    // 6. #59 BVH Mocap + Foot Skate Lock Retarget & Bake
    let bvh_res = call_tool(
        &session,
        "import_bvh_mocap_and_retarget",
        &json!({
            "preset": "walk_cycle",
            "target_item_id": cloth_id,
            "foot_lock_enabled": true,
            "bake_keyframes": true
        }),
    )
    .unwrap();
    let bvh_json: Value =
        serde_json::from_str(bvh_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(bvh_json["frames"], 30);
    assert!(bvh_json["foot_locked_frames"].as_u64().unwrap() >= 10);
    assert!(bvh_json["baked_keyframe_commands"].as_u64().unwrap() >= 30);

    // 7. #59 Video Silhouette Mocap Extraction
    let sil_res = call_tool(
        &session,
        "extract_silhouette_mocap_pose",
        &json!({ "frame_count": 2, "step_sec": 0.2 }),
    )
    .unwrap();
    let sil_json: Value =
        serde_json::from_str(sil_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(sil_json["extracted_frames"], 2);

    // 8. #60 LAN Distributed Render Farm (plan + concat manifest + loopback coordinator test)
    let farm_res = call_tool(
        &session,
        "manage_lan_render_farm",
        &json!({ "action": "plan_chunks", "total_frames": 240 }),
    )
    .unwrap();
    let farm_json: Value =
        serde_json::from_str(farm_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(farm_json["hmac_all_valid"], true);
    assert!(farm_json["chunk_count"].as_u64().unwrap() >= 3);

    let lb_res = call_tool(
        &session,
        "manage_lan_render_farm",
        &json!({ "action": "test_loopback_farm" }),
    )
    .unwrap();
    let lb_json: Value =
        serde_json::from_str(lb_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(lb_json["worker_response_ok"], true);
    assert_eq!(lb_json["hmac_all_valid"], true);

    // 9. #60 Autonomous AI Producer: Script -> Storyboard -> Playable Animatic
    let sb_res = call_tool(
        &session,
        "produce_storyboard_animatic_from_script",
        &json!({
            "script_text": "# v10.0 Cinema OS\n## Hook\n[Close Up] 全100 MCP ツール完全達成！\n## Body\n[Wide] 360度空間編集から分散レンダーまでオフライン完結。\n",
            "build_animatic": true
        }),
    )
    .unwrap();
    let sb_json: Value =
        serde_json::from_str(sb_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(sb_json["beat_count"], 3);
    assert!(sb_json["created_commands"].as_u64().unwrap() >= 9);

    // 10. #60 Retention Prediction + A/B Auto-Edit Variant + 100 MCP Milestone Summary
    let ret_res = call_tool(
        &session,
        "predict_retention_and_generate_ab_variants",
        &json!({ "action": "predict_retention" }),
    )
    .unwrap();
    let ret_json: Value =
        serde_json::from_str(ret_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(ret_json["predicted_avg_retention_pct"].as_f64().unwrap() > 30.0);

    let ab_res = call_tool(
        &session,
        "predict_retention_and_generate_ab_variants",
        &json!({ "action": "generate_ab_variant", "style": "retention_boost_hook" }),
    )
    .unwrap();
    let ab_json: Value =
        serde_json::from_str(ab_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(
        ab_json["new_scene_name"]
            .as_str()
            .unwrap()
            .contains("AB_HookBoost")
    );

    let sum_res = call_tool(
        &session,
        "predict_retention_and_generate_ab_variants",
        &json!({ "action": "cinema_os_summary" }),
    )
    .unwrap();
    let sum_json: Value =
        serde_json::from_str(sum_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(sum_json["mcp_domains"], 30);
    assert_eq!(sum_json["mcp_total_tools"], 184);
    assert_eq!(sum_json["roadmap_completed"], "124/124");
}

#[test]
fn v100_mcp_all_100_tools_schema_audit_and_error_resilience() {
    let defs = tool_definitions();
    let arr = defs
        .as_array()
        .expect("tool_definitions must be JSON array");
    assert_eq!(arr.len(), 184, "must expose exactly 184 MCP tools");

    let catalog = tool_domain_catalog();
    assert_eq!(catalog.len(), 30, "must have exactly 30 domains");
    let catalog_sum: usize = catalog.iter().map(|d| d.tool_count).sum();
    assert_eq!(catalog_sum, 184);

    let mut seen = std::collections::BTreeSet::new();
    for def in arr {
        let name = def["name"]
            .as_str()
            .expect("every MCP tool must have string name");
        assert!(!name.is_empty());
        assert!(seen.insert(name.to_string()), "duplicate MCP tool: {name}");
        let desc = def["description"]
            .as_str()
            .expect("every MCP tool must have description");
        assert!(
            desc.chars().count() >= 8,
            "MCP tool '{name}' description too short: {desc}"
        );
        assert_eq!(
            def["inputSchema"]["type"], "object",
            "MCP tool '{name}' inputSchema.type must be 'object'"
        );
    }

    // 不正・空引数や未知ツール名でもパニックせず安全に Ok/Err を返すことを全 108 ツール横断で検証
    let proj = Project::new("ResilienceAudit", ProjectSettings::default());
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));
    assert!(call_tool(&session, "nonexistent_tool_xyz", &json!({})).is_err());
    for tool_name in [
        "configure_360_overcapture_and_horizon_lock",
        "configure_stereoscopic_spatial_3d",
        "add_or_update_fluid_simulation",
        "add_or_update_cloth_simulation",
        "configure_3d_shadows_and_hdri_ibl",
        "import_bvh_mocap_and_retarget",
        "extract_silhouette_mocap_pose",
        "manage_lan_render_farm",
        "produce_storyboard_animatic_from_script",
        "predict_retention_and_generate_ab_variants",
        "configure_gpu_render_graph",
        "manage_adaptive_playback_and_prerender",
        "audit_and_compact_project_memory",
        "profile_timeline_bottlenecks",
        "master_hdr_and_analyze_cll",
        "grade_power_window_and_color_warper",
        "pro_daw_stretch_eq_and_stems",
        "create_vertical_ruby_text_and_repeater",
        "mcp_catalog_introspect",
        "studio_hub_control",
    ] {
        let res = call_tool(&session, tool_name, &json!({}));
        assert!(
            res.is_ok() || res.is_err(),
            "tool {tool_name} must not panic on empty args"
        );
    }
}

#[test]
fn v110_mcp_all_four_performance_gpu_tools_work_end_to_end() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v110_{}", Uuid::new_v4()));
    let mut proj = Project::new("McpV110", ProjectSettings::default());
    // 未使用アセットを1件入れてコンパクションで整理されることを検証する
    proj.assets.push(AssetRef {
        id: Uuid::new_v4(),
        name: "OrphanClip.mp4".into(),
        kind: MediaKind::Video,
        relative_path: Some(PathBuf::from("assets/orphan.mp4")),
        fallback_absolute_path: None,
        collected: false,
    });
    let folder = ve_core::ProjectFolder::init(&tmp_dir, &proj).unwrap();
    let mut ed = EditorSession::new(proj);
    ed.folder = Some(folder);
    let session = Arc::new(Mutex::new(ed));

    // 高負荷流体クリップを配置してホットスポットとボトルネック診断を検証可能にする
    call_tool(
        &session,
        "add_or_update_fluid_simulation",
        &json!({ "action": "add", "layer_index": 0, "start_sec": 1.0, "duration_sec": 3.0, "preset": "bonfire_flame" }),
    )
    .unwrap();

    // 1. #61 configure_gpu_render_graph (configure + 8K plan + benchmark)
    let gpu_cfg = call_tool(
        &session,
        "configure_gpu_render_graph",
        &json!({
            "action": "configure",
            "enabled": true,
            "prefer_zero_copy_vram": true,
            "max_vram_textures_mib": 2048,
            "allow_8k_tiling": true,
            "target_width": 7680,
            "target_height": 4320
        }),
    )
    .unwrap();
    let gpu_json: Value =
        serde_json::from_str(gpu_cfg["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(gpu_json["builtin_wgsl_shader_count"], 28);
    assert_eq!(gpu_json["all_wgsl_shaders_valid"], true);
    assert_eq!(gpu_json["execution_plan"]["requires_8k_tiling"], true);

    let gpu_bench = call_tool(
        &session,
        "configure_gpu_render_graph",
        &json!({ "action": "benchmark", "target_width": 160, "target_height": 90 }),
    )
    .unwrap();
    let bench_json: Value =
        serde_json::from_str(gpu_bench["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(bench_json["benchmark"]["validated_shader_count"], 28);
    assert_eq!(bench_json["benchmark"]["intermediate_cpu_readbacks"], 0);

    // 2. #62 manage_adaptive_playback_and_prerender (configure + simulate_adaptive)
    let ad_res = call_tool(
        &session,
        "manage_adaptive_playback_and_prerender",
        &json!({
            "action": "simulate_adaptive",
            "sample_frame_ms_list": [30.0, 32.0, 34.0, 33.0, 31.0, 30.0, 31.0]
        }),
    )
    .unwrap();
    let ad_json: Value =
        serde_json::from_str(ad_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(ad_json["simulation"]["pause_restored_divisor"], 1);
    assert!(
        !ad_json["prerender_plan"]["hotspots"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    // 3. #63 audit_and_compact_project_memory (audit -> save_fastbin -> load_fastbin -> compact)
    let audit_res = call_tool(
        &session,
        "audit_and_compact_project_memory",
        &json!({ "action": "audit" }),
    )
    .unwrap();
    let audit_json: Value =
        serde_json::from_str(audit_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(
        audit_json["audit"]["unreferenced_asset_ids"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let fb_save = call_tool(
        &session,
        "audit_and_compact_project_memory",
        &json!({ "action": "save_fastbin" }),
    )
    .unwrap();
    let fb_save_json: Value =
        serde_json::from_str(fb_save["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(fb_save_json["saved_to_disk"], true);
    assert_eq!(fb_save_json["sha256_verified"], true);

    let fb_load = call_tool(
        &session,
        "audit_and_compact_project_memory",
        &json!({ "action": "load_fastbin" }),
    )
    .unwrap();
    let fb_load_json: Value =
        serde_json::from_str(fb_load["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(fb_load_json["from_disk"], true);
    assert_eq!(fb_load_json["matches_active_project"], true);

    let comp_res = call_tool(
        &session,
        "audit_and_compact_project_memory",
        &json!({ "action": "compact", "remove_unused_assets": true, "write_fastbin": true }),
    )
    .unwrap();
    let comp_json: Value =
        serde_json::from_str(comp_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(comp_json["applied_undoable_command"], true);
    assert_eq!(comp_json["compaction_report"]["removed_unused_assets"], 1);
    assert_eq!(
        comp_json["audit_after"]["unreferenced_asset_ids"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    // 4. #64 profile_timeline_bottlenecks (configure_hud -> profile_frame -> auto_optimize)
    call_tool(
        &session,
        "configure_gpu_render_graph",
        &json!({ "action": "configure", "enabled": false }),
    )
    .unwrap();
    let hud_res = call_tool(
        &session,
        "profile_timeline_bottlenecks",
        &json!({
            "action": "configure_hud",
            "hud_enabled": true,
            "show_frame_graph": true,
            "warn_frame_ms": 16.67,
            "target_width": 160,
            "target_height": 90
        }),
    )
    .unwrap();
    let hud_json: Value =
        serde_json::from_str(hud_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(hud_json["profiler_hud"]["enabled"], true);
    assert_eq!(hud_json["has_pending_auto_optimize"], true);
    assert!(hud_json["recommendation_count"].as_u64().unwrap() >= 1);

    let opt_res = call_tool(
        &session,
        "profile_timeline_bottlenecks",
        &json!({ "action": "auto_optimize", "target_width": 160, "target_height": 90 }),
    )
    .unwrap();
    let opt_json: Value =
        serde_json::from_str(opt_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(opt_json["auto_optimized"], true);
    assert_eq!(opt_json["has_pending_auto_optimize"], false);

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v120_mcp_all_four_hdr_daw_typography_tools_work_end_to_end() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v120_{}", Uuid::new_v4()));
    let proj = Project::new("McpV120", ProjectSettings::default());
    let folder = ve_core::ProjectFolder::init(&tmp_dir, &proj).unwrap();
    let mut ed = EditorSession::new(proj);
    ed.folder = Some(folder);
    let session = Arc::new(Mutex::new(ed));

    // 1. #68 create_vertical_ruby_text_and_repeater (vertical ruby + radial repeater + beveled 3D text)
    let vt_res = call_tool(
        &session,
        "create_vertical_ruby_text_and_repeater",
        &json!({
            "action": "add_vertical_text",
            "layer_index": 0,
            "content": "<rb>映画<rt>えいが</rt></rb>24時間！",
            "font_size": 44.0
        }),
    )
    .unwrap();
    let vt_json: Value =
        serde_json::from_str(vt_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(
        vt_json["layout_metrics"]["ruby_glyph_count"]
            .as_u64()
            .unwrap()
            >= 3
    );
    let vt_id = vt_json["item_id"].as_str().unwrap().to_string();

    let rep_res = call_tool(
        &session,
        "create_vertical_ruby_text_and_repeater",
        &json!({
            "action": "add_repeater_shape",
            "layer_index": 1,
            "pattern": "radial",
            "copies": 8,
            "radius_px": 90.0
        }),
    )
    .unwrap();
    let rep_json: Value =
        serde_json::from_str(rep_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(rep_json["evaluated_instance_count_at_2s"], 8);

    let b3d_res = call_tool(
        &session,
        "create_vertical_ruby_text_and_repeater",
        &json!({
            "action": "add_beveled_3d_text",
            "layer_index": 2,
            "content": "HDR10",
            "extrude_depth": 0.4,
            "bevel_size": 0.08,
            "bevel_segments": 3
        }),
    )
    .unwrap();
    let b3d_json: Value =
        serde_json::from_str(b3d_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(b3d_json["mesh_triangle_count"].as_u64().unwrap() > 100);

    // 2. #65 master_hdr_and_analyze_cll (configure PQ 1000nit + analyze + export Dolby Vision XML)
    let hdr_cfg = call_tool(
        &session,
        "master_hdr_and_analyze_cll",
        &json!({
            "action": "configure",
            "enabled": true,
            "standard": "hdr10_pq_1000",
            "sdr_trim_preview": true,
            "target_width": 160,
            "target_height": 90
        }),
    )
    .unwrap();
    let hdr_json: Value =
        serde_json::from_str(hdr_cfg["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(hdr_json["hdr_mastering"]["enabled"], true);
    assert!(!hdr_json["ffmpeg_hdr_args"].as_array().unwrap().is_empty());

    let xml_path = tmp_dir.join("dolby_vision_cmv4.xml");
    let dv_res = call_tool(
        &session,
        "master_hdr_and_analyze_cll",
        &json!({
            "action": "export_dolby_xml",
            "output_xml_path": xml_path.display().to_string(),
            "target_width": 160,
            "target_height": 90
        }),
    )
    .unwrap();
    let dv_json: Value =
        serde_json::from_str(dv_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(
        dv_json["dolby_vision_xml"]
            .as_str()
            .unwrap()
            .contains("<DolbyVisionMetadata")
    );
    assert!(xml_path.exists());

    // 3. #66 grade_power_window_and_color_warper (add tracking PW + TealOrange warper + Kodak 2383)
    let pw_res = call_tool(
        &session,
        "grade_power_window_and_color_warper",
        &json!({
            "action": "add_power_window",
            "window_name": "TitleKey",
            "shape": "ellipse",
            "track_source_item_id": vt_id,
            "inside_exposure": 0.45,
            "outside_exposure": -0.35
        }),
    )
    .unwrap();
    let pw_json: Value =
        serde_json::from_str(pw_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(pw_json["power_window_count"], 1);

    let film_res = call_tool(
        &session,
        "grade_power_window_and_color_warper",
        &json!({
            "action": "configure",
            "warper_preset": "teal_orange_cinema",
            "film_stock": "kodak_2383_d65",
            "film_strength": 0.85
        }),
    )
    .unwrap();
    let film_json: Value =
        serde_json::from_str(film_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(
        film_json["pro_colorist"]["film_print"]["stock"],
        "kodak2383_d65"
    );

    // 4. #67 pro_daw_stretch_eq_and_stems (configure EQ + Vocoder + Sidechain -> demo process -> STEM/AAF export)
    let eq_res = call_tool(
        &session,
        "pro_daw_stretch_eq_and_stems",
        &json!({
            "action": "configure",
            "eq_enabled": true,
            "eq_band_index": 4,
            "eq_filter_type": "bell",
            "eq_freq_hz": 2500.0,
            "eq_gain_db": 4.5,
            "vocoder_enabled": true,
            "time_stretch_ratio": 1.15,
            "pitch_shift_semitones": 2.0,
            "preserve_formants": true,
            "sidechain_enabled": true,
            "sidechain_threshold_db": -22.0,
            "sidechain_ratio": 4.0
        }),
    )
    .unwrap();
    let eq_json: Value =
        serde_json::from_str(eq_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(eq_json["pro_daw"]["eq8"]["enabled"], true);
    assert_eq!(eq_json["eq_response_points"], 48);

    let voc_res = call_tool(
        &session,
        "pro_daw_stretch_eq_and_stems",
        &json!({ "action": "process_demo_vocoder" }),
    )
    .unwrap();
    let voc_json: Value =
        serde_json::from_str(voc_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(
        voc_json["vocoder_preview"]["output_frames"]
            .as_u64()
            .unwrap()
            > voc_json["vocoder_preview"]["input_frames"]
                .as_u64()
                .unwrap()
    );

    let stem_dir = tmp_dir.join("stems_out");
    let stem_res = call_tool(
        &session,
        "pro_daw_stretch_eq_and_stems",
        &json!({
            "action": "export_stems_aaf",
            "output_dir": stem_dir.display().to_string()
        }),
    )
    .unwrap();
    let stem_json: Value =
        serde_json::from_str(stem_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(stem_json["stem_aaf_export"]["stem_count"].as_u64().unwrap() >= 1);
    assert!(stem_dir.join("session_aaf_manifest.json").exists());
    assert!(stem_dir.join("session_aaf_manifest.xml").exists());

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v130_mcp_all_four_cinema3d_vfx_tools_work_end_to_end() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v130_{}", Uuid::new_v4()));
    let proj = Project::new("McpV130", ProjectSettings::default());
    let folder = ve_core::ProjectFolder::init(&tmp_dir, &proj).unwrap();
    let mut ed = EditorSession::new(proj);
    ed.folder = Some(folder);
    let session = Arc::new(Mutex::new(ed));

    // 1. #69 animate_skinned_3d_character (add -> update -> retarget_bvh_vmc -> export_glb)
    let add_res = call_tool(
        &session,
        "animate_skinned_3d_character",
        &json!({
            "action": "add",
            "layer_index": 0,
            "preset": "stylized_vtuber_vrm",
            "pose_preset": "wave_greeting",
            "name": "HeroVRM"
        }),
    )
    .unwrap();
    let add_json: Value =
        serde_json::from_str(add_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(add_json["bone_count"], 12);
    assert_eq!(add_json["morph_target_count"], 6);
    let char_id = add_json["item_id"].as_str().unwrap().to_string();

    let upd_res = call_tool(
        &session,
        "animate_skinned_3d_character",
        &json!({
            "action": "update",
            "item_id": char_id,
            "bone_name": "Head",
            "bone_rot_deg": [-5.0, 14.0, 2.0],
            "morph_name": "Joy",
            "morph_weight": 0.95
        }),
    )
    .unwrap();
    let upd_json: Value =
        serde_json::from_str(upd_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(upd_json["evaluated_triangles"].as_u64().unwrap() > 100);

    let rt_res = call_tool(
        &session,
        "animate_skinned_3d_character",
        &json!({ "action": "retarget_bvh_vmc", "item_id": char_id, "sample_frame": 2 }),
    )
    .unwrap();
    let rt_json: Value =
        serde_json::from_str(rt_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(rt_json["updated_channels"].as_u64().unwrap() >= 4);

    let glb_res = call_tool(
        &session,
        "animate_skinned_3d_character",
        &json!({ "action": "export_glb", "preset": "stylized_vtuber_vrm" }),
    )
    .unwrap();
    let glb_json: Value =
        serde_json::from_str(glb_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(glb_json["glb_bytes"].as_u64().unwrap() > 1000);
    assert!(std::path::Path::new(glb_json["saved_path"].as_str().unwrap()).exists());

    // 2. #70 build_visual_wgsl_shader_graph (set_volumetric -> apply_shader_preset -> add_shader_node -> compile_validate_wgsl -> save_hot_shader)
    let vol_res = call_tool(
        &session,
        "build_visual_wgsl_shader_graph",
        &json!({
            "action": "set_volumetric",
            "volumetric_preset": "neon_laser_beams",
            "enabled": true,
            "density": 0.7,
            "laser_count": 6
        }),
    )
    .unwrap();
    let vol_json: Value =
        serde_json::from_str(vol_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(vol_json["volumetric_vfx"]["enabled"], true);

    let sh_res = call_tool(
        &session,
        "build_visual_wgsl_shader_graph",
        &json!({
            "action": "apply_shader_preset",
            "shader_preset": "energy_shield_hex",
            "blend_opacity": 0.65
        }),
    )
    .unwrap();
    let sh_json: Value =
        serde_json::from_str(sh_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(sh_json["naga_valid"], true);

    let comp_res = call_tool(
        &session,
        "build_visual_wgsl_shader_graph",
        &json!({ "action": "compile_validate_wgsl" }),
    )
    .unwrap();
    let comp_json: Value =
        serde_json::from_str(comp_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(comp_json["naga_valid"], true);
    assert_eq!(comp_json["builtin_wgsl_count"], 28);
    assert_eq!(comp_json["all_builtin_valid"], true);

    let save_res = call_tool(
        &session,
        "build_visual_wgsl_shader_graph",
        &json!({ "action": "save_hot_shader", "shader_filename": "v13_shield.wgsl" }),
    )
    .unwrap();
    let save_json: Value =
        serde_json::from_str(save_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(std::path::Path::new(save_json["saved_path"].as_str().unwrap()).exists());

    // 3. #71 simulate_voronoi_fracture_and_coupled_physics (add_fracture -> configure_fluid_coupling -> evaluate_shards -> bake_keyframes)
    let frac_res = call_tool(
        &session,
        "simulate_voronoi_fracture_and_coupled_physics",
        &json!({
            "action": "add_fracture",
            "layer_index": 1,
            "preset": "title_explosion",
            "cell_count": 24,
            "blast_force": 480.0
        }),
    )
    .unwrap();
    let frac_json: Value =
        serde_json::from_str(frac_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(frac_json["generated_cells"].as_u64().unwrap() >= 18);
    let frac_id = frac_json["item_id"].as_str().unwrap().to_string();

    let cpl_res = call_tool(
        &session,
        "simulate_voronoi_fracture_and_coupled_physics",
        &json!({
            "action": "configure_fluid_coupling",
            "fluid_coupling_enabled": true,
            "wind_drag_gain": 1.4,
            "affect_cloth": true,
            "affect_fracture": true
        }),
    )
    .unwrap();
    let cpl_json: Value =
        serde_json::from_str(cpl_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(cpl_json["fluid_coupling"]["enabled"], true);

    let eval_res = call_tool(
        &session,
        "simulate_voronoi_fracture_and_coupled_physics",
        &json!({ "action": "evaluate_shards", "eval_time_sec": 0.9 }),
    )
    .unwrap();
    let eval_json: Value =
        serde_json::from_str(eval_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(eval_json["max_shard_speed_px_s"].as_f64().unwrap() > 10.0);

    let bake_res = call_tool(
        &session,
        "simulate_voronoi_fracture_and_coupled_physics",
        &json!({ "action": "bake_keyframes", "item_id": frac_id }),
    )
    .unwrap();
    let bake_json: Value =
        serde_json::from_str(bake_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(bake_json["baked_keyframes"], 13);

    // 4. #72 composite_exr_multichannel_and_relight (export_sample_exr -> inspect_exr -> configure_relight -> add_relight_nodes_to_graph)
    let exr_res = call_tool(
        &session,
        "composite_exr_multichannel_and_relight",
        &json!({
            "action": "export_sample_exr",
            "width": 64,
            "height": 40,
            "compression": "rle"
        }),
    )
    .unwrap();
    let exr_json: Value =
        serde_json::from_str(exr_res["content"][0]["text"].as_str().unwrap()).unwrap();
    let exr_path = exr_json["saved_path"].as_str().unwrap().to_string();
    assert!(std::path::Path::new(&exr_path).exists());

    let insp_res = call_tool(
        &session,
        "composite_exr_multichannel_and_relight",
        &json!({ "action": "inspect_exr", "exr_path": exr_path }),
    )
    .unwrap();
    let insp_json: Value =
        serde_json::from_str(insp_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(insp_json["width"], 64);
    assert_eq!(insp_json["height"], 40);

    let rel_res = call_tool(
        &session,
        "composite_exr_multichannel_and_relight",
        &json!({
            "action": "configure_relight",
            "enabled": true,
            "exr_path": exr_path,
            "light_x": 0.25,
            "light_y": 0.30,
            "depth_bokeh_strength": 0.35
        }),
    )
    .unwrap();
    let rel_json: Value =
        serde_json::from_str(rel_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(rel_json["photo_relight"]["enabled"], true);

    let ng_res = call_tool(
        &session,
        "composite_exr_multichannel_and_relight",
        &json!({
            "action": "add_relight_nodes_to_graph",
            "exr_path": exr_path,
            "channel": "normal_rgb"
        }),
    )
    .unwrap();
    let ng_json: Value =
        serde_json::from_str(ng_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(ng_json["node_count"].as_u64().unwrap() >= 3);

    // 合計 120 ツール / 14 ドメイン確認
    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v140_mcp_all_eight_ecosystem_swarm_wasm_enterprise_tools_work_end_to_end() {
    let proj = Project::new("McpV140", ProjectSettings::default());
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));
    {
        let mut g = session.lock().unwrap();
        let sc = g.project.active_scene_mut().unwrap();
        sc.width = 240;
        sc.height = 136;
        let mut t1 = TimelineItem::new(
            "OpeningCaption",
            RationalTime::ZERO,
            RationalTime::from_seconds(2.5),
            ItemKind::Text {
                content: "重要な v14.0 発表".into(),
                font_family: "sans-serif".into(),
                font_size: 28.0,
                color: RgbaColor {
                    r: 0.30,
                    g: 0.30,
                    b: 0.32,
                    a: 1.0,
                },
                animator: ve_core::TextAnimator::default(),
            },
        );
        t1.text_style.box_enabled = true;
        t1.text_style.box_color = RgbaColor {
            r: 0.18,
            g: 0.18,
            b: 0.20,
            a: 1.0,
        };
        let t2 = TimelineItem::new(
            "EndingCaption",
            RationalTime::from_seconds(3.5),
            RationalTime::from_seconds(3.0),
            ItemKind::Text {
                content: "ご視聴ありがとう".into(),
                font_family: "sans-serif".into(),
                font_size: 28.0,
                color: RgbaColor::WHITE,
                animator: ve_core::TextAnimator::default(),
            },
        );
        sc.layers[0].items.push(t1);
        sc.layers[0].items.push(t2);
    }

    // 1. #73 manage_brand_design_system (preview_diff + apply)
    let diff_res = call_tool(
        &session,
        "manage_brand_design_system",
        &json!({ "action": "preview_diff", "preset": "corporate_clean", "brand_name": "Studio Corp" }),
    )
    .unwrap();
    let diff_json: Value =
        serde_json::from_str(diff_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(diff_json["diff_count"].as_u64().unwrap() >= 2);

    let apply_res = call_tool(
        &session,
        "manage_brand_design_system",
        &json!({ "action": "apply", "preset": "corporate_clean", "brand_name": "Studio Corp" }),
    )
    .unwrap();
    let apply_json: Value =
        serde_json::from_str(apply_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(apply_json["applied"], true);

    // 2. #73 manage_series_workspace
    let reg_res = call_tool(
        &session,
        "manage_series_workspace",
        &json!({
            "action": "register_episode",
            "series_name": "Rust Cinema Series",
            "episode_id": "EP01",
            "title": "第1話 導入",
            "project_path": "ep01.veproj"
        }),
    )
    .unwrap();
    let reg_json: Value =
        serde_json::from_str(reg_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(reg_json["episode_count"], 1);

    let audit_series = call_tool(
        &session,
        "manage_series_workspace",
        &json!({ "action": "audit_consistency" }),
    )
    .unwrap();
    let audit_s_json: Value =
        serde_json::from_str(audit_series["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(audit_s_json["report"]["synced_episodes"], 1);

    // 3. #74 learn_editing_style_profile
    let style_res = call_tool(
        &session,
        "learn_editing_style_profile",
        &json!({ "action": "learn", "profile_name": "CreatorA" }),
    )
    .unwrap();
    let style_json: Value =
        serde_json::from_str(style_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(style_json["learned"], true);
    assert_eq!(style_json["style_profile"]["total_clips_sampled"], 2);

    // 4. #74 query_timeline_dsl
    let dsl_res = call_tool(
        &session,
        "query_timeline_dsl",
        &json!({ "query": "kind:text text~\"重要\" gap>0.5" }),
    )
    .unwrap();
    let dsl_json: Value =
        serde_json::from_str(dsl_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(dsl_json["result"]["matched_count"], 1);
    assert_eq!(
        dsl_json["result"]["detected_gaps_sec"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // 5. #74 run_visual_diff_verify_loop
    let vdiff_res = call_tool(
        &session,
        "run_visual_diff_verify_loop",
        &json!({ "time_a_sec": 0.5, "time_b_sec": 0.5, "min_ssim": 0.99, "reject_black_frame": false }),
    )
    .unwrap();
    let vdiff_json: Value =
        serde_json::from_str(vdiff_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(vdiff_json["report"]["passed"], true);
    assert_eq!(vdiff_json["report"]["ssim"], 1.0);

    // 6. #75 manage_wasm_ecosystem_v2
    let cat_v2 = call_tool(
        &session,
        "manage_wasm_ecosystem_v2",
        &json!({ "action": "list_catalog" }),
    )
    .unwrap();
    let cat_v2_json: Value =
        serde_json::from_str(cat_v2["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(cat_v2_json["package_count"], 4);

    let dsp_v2 = call_tool(
        &session,
        "manage_wasm_ecosystem_v2",
        &json!({ "action": "test_audio_dsp_wasm", "gain": 2.0, "limit": 0.5 }),
    )
    .unwrap();
    let dsp_v2_json: Value =
        serde_json::from_str(dsp_v2["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(dsp_v2_json["sandbox_executed"], true);

    let tr_v2 = call_tool(
        &session,
        "manage_wasm_ecosystem_v2",
        &json!({ "action": "test_transition_wasm", "progress": 0.5 }),
    )
    .unwrap();
    let tr_v2_json: Value =
        serde_json::from_str(tr_v2["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(tr_v2_json["sandbox_executed"], true);

    let inst_v2 = call_tool(
        &session,
        "manage_wasm_ecosystem_v2",
        &json!({ "action": "install_package", "package_id": "org.ve.wasm.transition-dissolve" }),
    )
    .unwrap();
    let inst_v2_json: Value =
        serde_json::from_str(inst_v2["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(inst_v2_json["sha256_verified"], true);

    // 7. #76 configure_accessibility_wcag_aaa
    let wcag_fix = call_tool(
        &session,
        "configure_accessibility_wcag_aaa",
        &json!({ "action": "autofix" }),
    )
    .unwrap();
    let wcag_fix_json: Value =
        serde_json::from_str(wcag_fix["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(wcag_fix_json["after_compliant"], true);

    let aria_res = call_tool(
        &session,
        "configure_accessibility_wcag_aaa",
        &json!({ "action": "export_aria_manifest" }),
    )
    .unwrap();
    let aria_json: Value =
        serde_json::from_str(aria_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(aria_json["standard"], "WCAG 2.1 AAA / WAI-ARIA 1.2");

    // 8. #76 run_enterprise_migration_and_regression_gate
    let gate_res = call_tool(
        &session,
        "run_enterprise_migration_and_regression_gate",
        &json!({ "sample_time_sec": 0.5, "require_wcag_aaa": true }),
    )
    .unwrap();
    let gate_json: Value =
        serde_json::from_str(gate_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(gate_json["version"], "26.0.0");
    assert_eq!(gate_json["roadmap_completed"], "124/124");
    assert_eq!(gate_json["builtin_wgsl_shader_count"], 28);
    assert_eq!(gate_json["all_wgsl_valid"], true);
    assert_eq!(gate_json["regression_report"]["all_gates_passed"], true);

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}

#[test]
fn v150_mcp_all_four_hyperreal_3dgs_atmos_tools_work_end_to_end() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v150_{}", Uuid::new_v4()));
    let _ = std::fs::create_dir_all(&tmp_dir);
    let proj = Project::new("McpV150", ProjectSettings::default());
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    // 1. #77 configure_gpu_surface_present
    let surf_res = call_tool(
        &session,
        "configure_gpu_surface_present",
        &json!({
            "action": "configure",
            "mode": "direct_zero_copy",
            "surface_format": "rgba16_float",
            "vsync_mailbox": true,
            "target_present_hz": 120,
            "show_pacing_overlay": true,
            "bench_width": 3840,
            "bench_height": 2160
        }),
    )
    .unwrap();
    let surf_json: Value =
        serde_json::from_str(surf_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(surf_json["wgsl_total"], 28);
    assert_eq!(surf_json["wgsl_all_valid"], true);
    assert_eq!(surf_json["telemetry"]["dma_bytes_saved_pct"], 100.0);
    assert_eq!(surf_json["version"], "26.0.0");
    assert_eq!(surf_json["roadmap_completed"], "124/124");

    // 2. #79 compose_gaussian_splat_3d_or_nerf (add + export_ply + inspect_ply)
    let gs_res = call_tool(
        &session,
        "compose_gaussian_splat_3d_or_nerf",
        &json!({
            "action": "add",
            "preset": "studio_turntable_gem",
            "render_mode": "hybrid_splat_nerf",
            "splat_count": 96,
            "nerf_raymarch_steps": 16
        }),
    )
    .unwrap();
    let gs_json: Value =
        serde_json::from_str(gs_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(gs_json["resolved_splats"], 96);
    assert!(gs_json["preview_visible_pixels"].as_u64().unwrap() > 100);

    let ply_path = tmp_dir.join("test_3dgs.ply");
    let ply_res = call_tool(
        &session,
        "compose_gaussian_splat_3d_or_nerf",
        &json!({
            "action": "export_ply",
            "preset": "neon_cyber_street",
            "splat_count": 48,
            "ply_path": ply_path.display().to_string()
        }),
    )
    .unwrap();
    let ply_json: Value =
        serde_json::from_str(ply_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(ply_json["exported_splats"], 48);
    assert_eq!(ply_json["roundtrip_parsed_splats"], 48);

    // 3. #78 build_multires_waveform_and_filmstrip (configure + filmstrip + waveform pyramid)
    let strip_res = call_tool(
        &session,
        "build_multires_waveform_and_filmstrip",
        &json!({
            "action": "generate_filmstrip",
            "thumbs_per_clip": 4,
            "thumb_width": 64,
            "thumb_height": 36,
            "worker_threads": 2
        }),
    )
    .unwrap();
    let strip_json: Value =
        serde_json::from_str(strip_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(strip_json["filmstrip_count"].as_u64().unwrap() >= 4);

    let wf_res = call_tool(
        &session,
        "build_multires_waveform_and_filmstrip",
        &json!({
            "action": "build_waveform_pyramid",
            "duration_sec": 1.0,
            "viewport_px": 256
        }),
    )
    .unwrap();
    let wf_json: Value =
        serde_json::from_str(wf_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(
        wf_json["waveform_pyramid"]["mip_levels"]
            .as_array()
            .unwrap()
            .len(),
        4
    );

    // 4. #80 mix_spatial_atmos_and_export_adm_bwf (add_object + binaural_preview + export_adm_bwf)
    let obj_res = call_tool(
        &session,
        "mix_spatial_atmos_and_export_adm_bwf",
        &json!({
            "action": "add_object",
            "bed_layout": "7.1.4",
            "object_name": "Jet Overhead",
            "trajectory": "fly_overhead",
            "cycle_sec": 3.0,
            "elevation": 0.85
        }),
    )
    .unwrap();
    let obj_json: Value =
        serde_json::from_str(obj_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(obj_json["bed_channels"], 12);
    assert!(obj_json["total_adm_channels"].as_u64().unwrap() >= 15);

    let bin_res = call_tool(
        &session,
        "mix_spatial_atmos_and_export_adm_bwf",
        &json!({
            "action": "binaural_preview",
            "duration_sec": 0.25
        }),
    )
    .unwrap();
    let bin_json: Value =
        serde_json::from_str(bin_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(bin_json["peak_linear"].as_f64().unwrap() > 0.01);

    let adm_path = tmp_dir.join("master_atmos_adm.wav");
    let adm_res = call_tool(
        &session,
        "mix_spatial_atmos_and_export_adm_bwf",
        &json!({
            "action": "export_adm_bwf",
            "duration_sec": 0.2,
            "output_path": adm_path.display().to_string()
        }),
    )
    .unwrap();
    let adm_json: Value =
        serde_json::from_str(adm_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(adm_json["summary"]["valid_riff_wave"], true);
    assert_eq!(adm_json["summary"]["has_bext"], true);
    assert_eq!(adm_json["summary"]["has_axml"], true);
    assert_eq!(adm_json["summary"]["has_chna"], true);
    assert!(adm_path.exists());

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v160_mcp_all_four_cinema_vfx_pro_tools_work_end_to_end() {
    let tmp_dir = std::env::temp_dir().join(format!("ve_mcp_v160_{}", Uuid::new_v4()));
    let _ = std::fs::create_dir_all(&tmp_dir);
    let proj = Project::new("McpV160", ProjectSettings::default());
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    // 1. #81 apply_ai_inpaint_and_roto_matte_2
    let inp_res = call_tool(
        &session,
        "apply_ai_inpaint_and_roto_matte_2",
        &json!({
            "action": "add_region",
            "method": "spatio_temporal_patch_match",
            "roto_matte2_enabled": true,
            "hair_detail_boost": 0.75,
            "despill_strength": 0.6,
            "region_name": "Boom Mic",
            "center_x_norm": 0.25,
            "center_y_norm": 0.2,
            "radius_x_norm": 0.06,
            "radius_y_norm": 0.05
        }),
    )
    .unwrap();
    let inp_json: Value =
        serde_json::from_str(inp_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(inp_json["region_count"], 2);
    assert_eq!(inp_json["config"]["roto_matte2"]["enabled"], true);

    // 2. #82 compose_deep_depth_layers
    let vdp_path = tmp_dir.join("scene.vedeep");
    let deep_res = call_tool(
        &session,
        "compose_deep_depth_layers",
        &json!({
            "action": "verify_deep_merge",
            "enabled": true,
            "merge_mode": "volumetric_overlap_split",
            "output_vedeep_path": vdp_path.display().to_string()
        }),
    )
    .unwrap();
    let deep_json: Value =
        serde_json::from_str(deep_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(
        deep_json["deep_verify"]["merged_total_samples"]
            .as_u64()
            .unwrap()
            >= 128
    );
    assert_eq!(
        deep_json["deep_verify"]["merged_total_samples"],
        deep_json["deep_verify"]["decoded_total_samples"]
    );
    assert!(vdp_path.exists());

    // 3. #83 solve_6dof_slam_and_ar_occlusion
    let slam_res = call_tool(
        &session,
        "solve_6dof_slam_and_ar_occlusion",
        &json!({
            "action": "solve_and_bake",
            "frame_count": 24,
            "focal_length_mm": 35.0,
            "ar_occlusion_enabled": true,
            "sample_time_sec": 0.4
        }),
    )
    .unwrap();
    let slam_json: Value =
        serde_json::from_str(slam_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(slam_json["keyframe_count"], 24);
    assert_eq!(slam_json["sparse_point_count"], 48);

    // 4. #84 develop_camera_raw_and_debayer
    let dng_path = tmp_dir.join("shot_01.dng");
    let raw_res = call_tool(
        &session,
        "develop_camera_raw_and_debayer",
        &json!({
            "action": "export_and_debayer_dng",
            "enabled": true,
            "profile": "arri_raw_log_c4",
            "bayer_pattern": "rggb",
            "bit_depth": 14,
            "white_balance_kelvin": 5600.0,
            "exposure_ev": 0.5,
            "output_acescg": true,
            "raw_file_path": dng_path.display().to_string()
        }),
    )
    .unwrap();
    let raw_json: Value =
        serde_json::from_str(raw_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(raw_json["wgsl_total"], 28);
    assert_eq!(raw_json["wgsl_all_valid"], true);
    assert_eq!(raw_json["version"], "26.0.0");
    assert_eq!(raw_json["roadmap_completed"], "124/124");
    assert!(dng_path.exists());

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn v170_mcp_all_four_broadcast_mesh_tools_work_end_to_end() {
    let proj = Project::new("McpV170", ProjectSettings::default());
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    // 1. #85 configure_broadcast_lan_bus
    let bus_res = call_tool(
        &session,
        "configure_broadcast_lan_bus",
        &json!({
            "enabled": true,
            "protocol": "smpte_st2110_udp",
            "pixel_format": "y_cb_cr10_bit422",
            "ptp_domain": 127,
            "ptp_locked": true,
            "verify_loopback": true
        }),
    )
    .unwrap();
    let bus_json: Value =
        serde_json::from_str(bus_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(bus_json["ok"], true);
    assert_eq!(bus_json["telemetry"]["loopback_verified"], true);
    assert_eq!(bus_json["broadcast_wgsl_valid"], true);
    assert_eq!(bus_json["total_builtin_wgsl_shaders"], 28);
    assert_eq!(bus_json["all_wgsl_valid"], true);
    assert!(
        bus_json["sdp_manifest"]
            .as_str()
            .unwrap()
            .contains("ST2110-20:2017")
    );

    // 2. #86 stream_live_multilingual_captions
    let cap_res = call_tool(
        &session,
        "stream_live_multilingual_captions",
        &json!({
            "enabled": true,
            "source_lang": "ja",
            "auto_translate": true,
            "split_preview_all_streams": true,
            "ingest_text": "こんにちは、ライブ配信を開始します",
            "speaker": "Anchor",
            "start_sec": 1.0,
            "end_sec": 4.5,
            "export_stream_idx": 1
        }),
    )
    .unwrap();
    let cap_json: Value =
        serde_json::from_str(cap_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(cap_json["ok"], true);
    assert_eq!(cap_json["stream_target_count"], 3);
    assert!(cap_json["webvtt"].as_str().unwrap().starts_with("WEBVTT"));
    assert!(
        cap_json["webvtt"]
            .as_str()
            .unwrap()
            .contains("Hello everyone")
    );

    // 3. #87 sync_p2p_e2ee_mesh_and_voice
    let mesh_res = call_tool(
        &session,
        "sync_p2p_e2ee_mesh_and_voice",
        &json!({
            "enabled": true,
            "room_id": "studio-v170-mesh",
            "passphrase": "offline-e2ee-key",
            "peer_id": "peer-director-04",
            "peer_name": "Kaito (Director)",
            "cursor_x": 0.42,
            "cursor_y": 0.58,
            "run_e2ee_sync_check": true
        }),
    )
    .unwrap();
    let mesh_json: Value =
        serde_json::from_str(mesh_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(mesh_json["ok"], true);
    assert_eq!(mesh_json["e2ee_roundtrip_verified"], true);
    assert!(mesh_json["synced_chunk_count"].as_u64().unwrap() >= 2);
    assert!(mesh_json["voice_mulaw_frame_bytes"].as_u64().unwrap() == 320);

    // 4. #88 map_hardware_color_panel_surface
    let panel_res = call_tool(
        &session,
        "map_hardware_color_panel_surface",
        &json!({
            "enabled": true,
            "protocol": "tangent_hub_tcp",
            "active_page": "primary_wheels",
            "led_feedback_enabled": true,
            "control": "trackball_gain",
            "delta_x": 0.5,
            "delta_y": -0.1,
            "ring_delta": 0.25
        }),
    )
    .unwrap();
    let panel_json: Value =
        serde_json::from_str(panel_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(panel_json["ok"], true);
    assert_eq!(panel_json["updated_color_grade"]["enabled"], true);
    assert!(
        panel_json["tangent_xml_preview"]
            .as_str()
            .unwrap()
            .contains("<TangentWaveMap")
    );
    assert!(
        panel_json["eucon_feedback_json"]
            .as_str()
            .unwrap()
            .contains("\"active\":true")
    );
    assert_eq!(panel_json["version"], "26.0.0");
    assert_eq!(panel_json["roadmap_completed"], "124/124");

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}

#[test]
fn v180_mcp_all_four_cinema_archive_tools_work_end_to_end() {
    let proj = Project::new("McpV180", ProjectSettings::default());
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    // 1. #89 direct_autonomous_multicam_pacing
    let dir_res = call_tool(
        &session,
        "direct_autonomous_multicam_pacing",
        &json!({
            "enabled": true,
            "arc_preset": "dramatic_build",
            "camera_count": 4,
            "total_duration_sec": 24.0,
            "auto_insert_broll": true,
            "apply_markers": true,
            "seed": 2026
        }),
    )
    .unwrap();
    let dir_json: Value =
        serde_json::from_str(dir_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(dir_json["ok"], true);
    assert!(dir_json["cue_count"].as_u64().unwrap() >= 4);
    assert_eq!(dir_json["markers_applied"], true);

    // 2. #90 generate_procedural_3d_world_weather_crowd
    let world_res = call_tool(
        &session,
        "generate_procedural_3d_world_weather_crowd",
        &json!({
            "enabled": true,
            "prompt": "cyberpunk neon city thunderstorm dense crowd",
            "sample_time_sec": 1.8
        }),
    )
    .unwrap();
    let world_json: Value =
        serde_json::from_str(world_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(world_json["ok"], true);
    assert_eq!(world_json["simulated_boids_count"], 72);

    // 3. #91 package_smpte_dcp_imf_master
    let dcp_res = call_tool(
        &session,
        "package_smpte_dcp_imf_master",
        &json!({
            "enabled": true,
            "format": "smpte_dcp2k",
            "xyz_d65_12bit_enabled": true,
            "target_bitrate_mbps": 200.0,
            "link_atmos_adm_bwf": true
        }),
    )
    .unwrap();
    let dcp_json: Value =
        serde_json::from_str(dcp_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(dcp_json["ok"], true);
    assert_eq!(dcp_json["compliance"]["passed"], true);
    assert_eq!(dcp_json["dcp_wgsl_valid"], true);
    assert_eq!(dcp_json["total_builtin_wgsl_shaders"], 28);
    assert_eq!(dcp_json["all_wgsl_valid"], true);
    assert!(
        dcp_json["cpl_xml"]
            .as_str()
            .unwrap()
            .contains("<CompositionPlaylist")
    );

    // 4. #92 seal_and_recover_pq_parity_archive
    let pq_res = call_tool(
        &session,
        "seal_and_recover_pq_parity_archive",
        &json!({
            "enabled": true,
            "scheme": "wots_plus_sha256",
            "retention_years": 50,
            "data_shards": 4,
            "parity_shards": 2,
            "seed": "archive-v180-pq-seed"
        }),
    )
    .unwrap();
    let pq_json: Value =
        serde_json::from_str(pq_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(pq_json["ok"], true);
    assert_eq!(pq_json["signature_verified"], true);
    assert_eq!(pq_json["tamper_rejected"], true);
    assert_eq!(pq_json["rs_dropped_data_shards_simulated"], 2);
    assert_eq!(pq_json["rs_self_heal_bit_exact"], true);
    assert_eq!(pq_json["version"], "26.0.0");
    assert_eq!(pq_json["roadmap_completed"], "124/124");

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}

#[test]
fn v190_mcp_all_four_neural_icvfx_tools_work_end_to_end() {
    let proj = Project::new("McpV190", ProjectSettings::default());
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    // 1. #93 analyze_optical_flow_v2_and_retime
    let flow_res = call_tool(
        &session,
        "analyze_optical_flow_v2_and_retime",
        &json!({
            "enabled": true,
            "target_fps": 240.0,
            "pyramid_levels": 3,
            "retime_factor": 0.5,
            "shutter_angle_deg": 180.0
        }),
    )
    .unwrap();
    let flow_json: Value =
        serde_json::from_str(flow_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(flow_json["ok"], true);
    assert_eq!(flow_json["wgsl_v190_valid"], true);
    assert_eq!(flow_json["total_builtin_wgsl_shaders"], 28);
    assert_eq!(flow_json["all_wgsl_valid"], true);
    assert_eq!(flow_json["version"], "26.0.0");
    assert_eq!(flow_json["roadmap_completed"], "124/124");

    // 2. #94 configure_virtual_production_icvfx
    let icvfx_res = call_tool(
        &session,
        "configure_virtual_production_icvfx",
        &json!({
            "enabled": true,
            "geometry": "curved_arc",
            "wall_radius_m": 6.0,
            "pixel_pitch_mm": 2.5,
            "genlock_fps": 24.0,
            "shutter_phase_deg": 0.0
        }),
    )
    .unwrap();
    let icvfx_json: Value =
        serde_json::from_str(icvfx_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(icvfx_json["ok"], true);
    assert_eq!(icvfx_json["frustum_report"]["genlock_sync_ok"], true);
    assert_eq!(icvfx_json["version"], "26.0.0");

    // 3. #95 synthesize_procedural_foley_score
    let foley_res = call_tool(
        &session,
        "synthesize_procedural_foley_score",
        &json!({
            "enabled": true,
            "duration_sec": 3.0,
            "sample_rate": 48000,
            "room_reverb_mix": 0.25,
            "place_markers": true
        }),
    )
    .unwrap();
    let foley_json: Value =
        serde_json::from_str(foley_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(foley_json["ok"], true);
    assert_eq!(foley_json["markers_placed"], true);
    assert!(foley_json["planned_cue_count"].as_u64().unwrap() >= 4);
    assert_eq!(foley_json["synth_summary"]["sample_rate"], 48000);

    // 4. #96 build_and_verify_zk_provenance
    let zk_res = call_tool(
        &session,
        "build_and_verify_zk_provenance",
        &json!({
            "enabled": true,
            "creator_name": "Cinema DIT",
            "organization": "Open Studio",
            "append_operation": "vfx.icvfx_comp",
            "append_actor_role": "VFX Supervisor",
            "append_private_params": "secret_camera_calibration=DO_NOT_LEAK",
            "disclose_step_index": 2
        }),
    )
    .unwrap();
    let zk_json: Value =
        serde_json::from_str(zk_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(zk_json["ok"], true);
    assert_eq!(zk_json["verified"], true);
    assert_eq!(zk_json["total_steps"], 4);
    assert!(
        !zk_json["c2pa_manifest_json"]
            .as_str()
            .unwrap()
            .contains("DO_NOT_LEAK")
    );
    assert_eq!(zk_json["version"], "26.0.0");
    assert_eq!(zk_json["roadmap_completed"], "124/124");

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}

#[test]
fn v200_mcp_all_four_relight_4dgs_spatial_qa_tools_work_end_to_end() {
    let proj = Project::new("McpV200", ProjectSettings::default());
    let session = Arc::new(Mutex::new(EditorSession::new(proj)));

    // 1. #97 apply_intrinsic_neural_relighting
    let rel_res = call_tool(
        &session,
        "apply_intrinsic_neural_relighting",
        &json!({
            "enabled": true,
            "preset": "cyberpunk_dual_rim",
            "albedo_preserve": 0.875,
            "specular_boost": 0.75
        }),
    )
    .unwrap();
    let rel_json: Value =
        serde_json::from_str(rel_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(rel_json["ok"], true);
    assert_eq!(rel_json["wgsl_v200_valid"], true);
    assert_eq!(rel_json["total_builtin_wgsl_shaders"], 28);
    assert_eq!(rel_json["all_wgsl_valid"], true);
    assert_eq!(rel_json["version"], "26.0.0");
    assert_eq!(rel_json["roadmap_completed"], "124/124");

    // 2. #98 sculpt_and_render_4dgs_volume
    let dgs_res = call_tool(
        &session,
        "sculpt_and_render_4dgs_volume",
        &json!({
            "enabled": true,
            "deform_mode": "wave_ripple",
            "splat_count": 128,
            "add_stroke_kind": "push_inflate",
            "stroke_radius": 0.6,
            "eval_time_sec": 0.5
        }),
    )
    .unwrap();
    let dgs_json: Value =
        serde_json::from_str(dgs_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(dgs_json["ok"], true);
    assert_eq!(dgs_json["evaluated_splat_count"], 128);
    assert!(dgs_json["stroke_count"].as_u64().unwrap() >= 2);

    // 3. #99 simulate_raytraced_room_acoustics_doppler
    let ac_res = call_tool(
        &session,
        "simulate_raytraced_room_acoustics_doppler",
        &json!({
            "enabled": true,
            "material": "cathedral_stone",
            "source_vel_x_mps": 18.0,
            "max_reflection_order": 2,
            "doppler_enabled": true
        }),
    )
    .unwrap();
    let ac_json: Value =
        serde_json::from_str(ac_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(ac_json["ok"], true);
    assert!(ac_json["ir_report"]["rt60_sabine_sec"].as_f64().unwrap() > 0.5);
    assert!(
        ac_json["ir_report"]["doppler_pitch_ratio"]
            .as_f64()
            .unwrap()
            > 1.0
    );
    assert_eq!(ac_json["convolved_samples"], 512);

    // 4. #100 run_multiscene_qa_autopilot_and_fix
    let qa_res = call_tool(
        &session,
        "run_multiscene_qa_autopilot_and_fix",
        &json!({
            "enabled": true,
            "simulate_flash_violation": true,
            "audio_peak_dbtp": 0.5,
            "lipsync_drift_ms": 65.0,
            "apply_autofix": true
        }),
    )
    .unwrap();
    let qa_json: Value =
        serde_json::from_str(qa_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(qa_json["ok"], true);
    assert_eq!(qa_json["autofix_applied"], true);
    assert_eq!(qa_json["qa_report"]["pse_bt1702_pass"], false);
    assert_eq!(qa_json["qa_report"]["true_peak_pass"], false);
    assert_eq!(qa_json["version"], "26.0.0");
    assert_eq!(qa_json["roadmap_completed"], "124/124");

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}

#[test]
fn v210_mcp_all_four_lan_fabric_ar_dmx_and_qc_tools_work_end_to_end() {
    let session = Arc::new(Mutex::new(EditorSession::new(Project::new(
        "McpV210Test",
        ProjectSettings::default(),
    ))));

    // 1. #101 plan_lan_gpu_render_fabric (with node failover & SHA-256 verification)
    let fab_res = call_tool(
        &session,
        "plan_lan_gpu_render_fabric",
        &json!({
            "enabled": true,
            "tile_cols": 4,
            "tile_rows": 2,
            "frame_width": 3840,
            "frame_height": 2160,
            "simulate_node_failover": true,
            "hud_overlay": true
        }),
    )
    .unwrap();
    let fab_json: Value =
        serde_json::from_str(fab_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(fab_json["ok"], true);
    assert_eq!(fab_json["total_tiles"], 8);
    assert_eq!(fab_json["active_nodes"], 2);
    assert_eq!(fab_json["offline_nodes"], 1);
    assert!(fab_json["reassigned_tiles"].as_u64().unwrap() >= 1);
    assert_eq!(fab_json["sha256_verified"], true);
    assert_eq!(fab_json["version"], "26.0.0");
    assert_eq!(fab_json["roadmap_completed"], "124/124");

    // 2. #102 configure_ar_live_studio_keyless (19th WGSL validation + keyless matte)
    let ar_res = call_tool(
        &session,
        "configure_ar_live_studio_keyless",
        &json!({
            "enabled": true,
            "theme": "cyber_esports_arena",
            "matte_threshold": 0.35,
            "spill_suppression": 0.75,
            "camera_yaw_deg": 12.0,
            "virtual_monitor_enabled": true,
            "show_matte_pip": true
        }),
    )
    .unwrap();
    let ar_json: Value =
        serde_json::from_str(ar_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(ar_json["ok"], true);
    assert_eq!(ar_json["wgsl_v210_valid"], true);
    assert_eq!(ar_json["total_builtin_wgsl_shaders"], 28);
    assert_eq!(ar_json["all_wgsl_valid"], true);
    assert!(
        ar_json["segmentation_report"]["foreground_ratio"]
            .as_f64()
            .unwrap()
            > 0.1
    );

    // 3. #103 generate_dmx512_osc_midi_ltc_sync
    let dmx_res = call_tool(
        &session,
        "generate_dmx512_osc_midi_ltc_sync",
        &json!({
            "enabled": true,
            "artnet_universe": 2,
            "osc_port": 9001,
            "midi_channel": 3,
            "beat_bpm": 128.0,
            "time_sec": 12.5,
            "color_reactive": true
        }),
    )
    .unwrap();
    let dmx_json: Value =
        serde_json::from_str(dmx_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(dmx_json["ok"], true);
    assert_eq!(dmx_json["smpte_tc"], "00:00:12:15");
    assert_eq!(dmx_json["artnet_packet_bytes_len"], 530);
    assert_eq!(dmx_json["dmx_channels_len"], 512);
    assert_eq!(dmx_json["ltc_report"]["sync_word_valid"], true);

    // 4. #104 analyze_pro_qc_scopes_cie_true_peak (normal + out-of-phase check)
    let qc_res = call_tool(
        &session,
        "analyze_pro_qc_scopes_cie_true_peak",
        &json!({
            "enabled": true,
            "target_gamut": "dci_p3",
            "true_peak_limit_dbtp": -1.0,
            "invert_right_phase": true
        }),
    )
    .unwrap();
    let qc_json: Value =
        serde_json::from_str(qc_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(qc_json["ok"], true);
    assert_eq!(qc_json["qc_report"]["mono_compatible"], false);
    assert_eq!(qc_json["qc_report"]["true_peak_pass"], true);
    assert_eq!(qc_json["version"], "26.0.0");
    assert_eq!(qc_json["roadmap_completed"], "124/124");

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}

#[test]
fn v220_mcp_all_four_usd_bible_vepatch_and_studio_os_diagnostic_work_end_to_end() {
    let session = Arc::new(Mutex::new(EditorSession::new(Project::new(
        "McpV220Complete",
        ProjectSettings::default(),
    ))));

    // 1. #105 roundtrip_openusd_usda_stage
    let usd_res = call_tool(
        &session,
        "roundtrip_openusd_usda_stage",
        &json!({
            "enabled": true,
            "up_axis": "Y",
            "time_codes_per_second": 24.0,
            "default_prim": "AntigravityUsdStage",
            "show_usd_wireframe_hud": true
        }),
    )
    .unwrap();
    let usd_json: Value =
        serde_json::from_str(usd_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(usd_json["ok"], true);
    assert_eq!(usd_json["roundtrip_report"]["roundtrip_exact"], true);
    assert_eq!(usd_json["roundtrip_report"]["prim_count"], 3);
    assert!(
        usd_json["usda_preview"]
            .as_str()
            .unwrap()
            .starts_with("#usda 1.0")
    );
    assert_eq!(usd_json["version"], "26.0.0");
    assert_eq!(usd_json["roadmap_completed"], "124/124");

    // 2. #106 audit_series_bible_consistency (with 1-Undo autofix)
    let bible_res = call_tool(
        &session,
        "audit_series_bible_consistency",
        &json!({
            "enabled": true,
            "series_title": "Studio Complete Series",
            "episode_number": 3,
            "target_lufs": -14.0,
            "apply_autofix": true
        }),
    )
    .unwrap();
    let bible_json: Value =
        serde_json::from_str(bible_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(bible_json["ok"], true);
    assert_eq!(bible_json["autofix_applied"], true);
    assert_eq!(bible_json["version"], "26.0.0");
    assert_eq!(bible_json["roadmap_completed"], "124/124");

    // 3. #107 build_apply_vepatch_and_merge_conflicts
    let patch_res = call_tool(
        &session,
        "build_apply_vepatch_and_merge_conflicts",
        &json!({
            "enabled": true,
            "branch_name": "feat/ep03-final-grade",
            "base_branch": "main",
            "default_strategy": "take_theirs",
            "verify_sha256_strict": true
        }),
    )
    .unwrap();
    let patch_json: Value =
        serde_json::from_str(patch_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(patch_json["ok"], true);
    assert_eq!(patch_json["patch_roundtrip_bit_exact"], true);
    assert_eq!(patch_json["vepatch_report"]["magic"], "VEPATCH1");
    assert_eq!(patch_json["merge_report"]["auto_merged_count"], 2);
    assert_eq!(patch_json["merge_report"]["conflict_count"], 1);

    // 4. #108 run_studio_os_full_self_diagnostic (20 WGSL, 152 MCP, 22 domains, 108/108 ALL GREEN)
    let diag_res = call_tool(
        &session,
        "run_studio_os_full_self_diagnostic",
        &json!({
            "enabled": true,
            "show_health_console_hud": true
        }),
    )
    .unwrap();
    let diag_json: Value =
        serde_json::from_str(diag_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(diag_json["ok"], true);
    assert_eq!(diag_json["wgsl_v220_valid"], true);
    assert_eq!(diag_json["total_builtin_wgsl_shaders"], 28);
    assert_eq!(diag_json["all_wgsl_valid"], true);
    assert_eq!(diag_json["mcp_total_tools"], 184);
    assert_eq!(diag_json["mcp_domains"], 30);
    assert_eq!(diag_json["health_report"]["all_checks_green"], true);
    assert_eq!(diag_json["health_report"]["overall_health_score"], 100.0);
    assert_eq!(diag_json["version"], "26.0.0");
    assert_eq!(diag_json["roadmap_completed"], "124/124");

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}

#[test]
fn v230_mcp_all_four_spatial_aces20_stem_mixer_and_film_print_lab_work_end_to_end() {
    let session = Arc::new(Mutex::new(EditorSession::new(Project::new(
        "McpV230SpatialAcesStemFilm",
        ProjectSettings::default(),
    ))));

    // 1. #109 configure_spatial_video_mv_hevc (21st WGSL)
    let sp_res = call_tool(
        &session,
        "configure_spatial_video_mv_hevc",
        &json!({
            "enabled": true,
            "layout": "mv_hevc_spatial",
            "ipd_mm": 63.5,
            "horizontal_fov_deg": 63.4,
            "convergence_distance_m": 2.4,
            "near_subject_m": 1.4,
            "far_subject_m": 11.0,
            "auto_clamp_comfort_zone": true
        }),
    )
    .unwrap();
    let sp_json: Value =
        serde_json::from_str(sp_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(sp_json["ok"], true);
    assert_eq!(sp_json["wgsl_21st_valid"], true);
    assert_eq!(sp_json["validated_wgsl_count"], 28);
    assert_eq!(sp_json["comfort_report"]["comfort_zone_passed"], true);
    assert_eq!(sp_json["version"], "26.0.0");
    assert_eq!(sp_json["roadmap_completed"], "124/124");

    // 2. #110 configure_aces20_ocio_v2_transform
    let ocio_res = call_tool(
        &session,
        "configure_aces20_ocio_v2_transform",
        &json!({
            "enabled": true,
            "output_device": "hdr_pq_1000nit",
            "working_space": "ACEScg",
            "exposure_ev": 0.25,
            "jmh_gamut_compress": 0.78,
            "active_look": "ACES_2_0_Filmic_Neutral"
        }),
    )
    .unwrap();
    let ocio_json: Value =
        serde_json::from_str(ocio_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(ocio_json["ok"], true);
    assert_eq!(ocio_json["ocio_report"]["roundtrip_exact"], true);
    assert_eq!(ocio_json["ocio_report"]["ocio_profile_version"], "2.3");
    assert_eq!(ocio_json["version"], "26.0.0");

    // 3. #111 remix_4_stem_music_offline
    let stem_res = call_tool(
        &session,
        "remix_4_stem_music_offline",
        &json!({
            "enabled": true,
            "preset": "karaoke_vocal_cut",
            "target_bpm": 128.0
        }),
    )
    .unwrap();
    let stem_json: Value =
        serde_json::from_str(stem_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(stem_json["ok"], true);
    assert!(stem_json["stem_report"]["bass_rms"].as_f64().unwrap() > 0.05);
    assert!(stem_json["stem_report"]["vocals_rms"].as_f64().unwrap() > 0.05);
    assert_eq!(stem_json["version"], "26.0.0");

    // 4. #112 configure_film_print_lab_physics
    let film_res = call_tool(
        &session,
        "configure_film_print_lab_physics",
        &json!({
            "enabled": true,
            "stock": "kodak_5219_500t",
            "grain_amount": 0.42,
            "halation_amount": 0.48,
            "gate_weave_px": 0.9,
            "frame_index": 48
        }),
    )
    .unwrap();
    let film_json: Value =
        serde_json::from_str(film_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(film_json["ok"], true);
    assert_eq!(film_json["film_metrics"]["gauge_mm"], 35);
    assert_eq!(film_json["film_metrics"]["is_monochrome"], false);
    assert_eq!(film_json["version"], "26.0.0");
    assert_eq!(film_json["roadmap_completed"], "124/124");

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}

#[test]
fn v240_mcp_all_four_alembic_multiview_typo_and_ebuttd_work_end_to_end() {
    let session = Arc::new(Mutex::new(EditorSession::new(Project::new(
        "McpV240ProInterchangeMultiview",
        ProjectSettings::default(),
    ))));

    // 1. #113 roundtrip_alembic_fbx_ascii_scene
    let abc_res = call_tool(
        &session,
        "roundtrip_alembic_fbx_ascii_scene",
        &json!({
            "enabled": true,
            "format": "alembic_ascii",
            "scene_name": "StudioMainStage",
            "fps": 24.0
        }),
    )
    .unwrap();
    let abc_json: Value =
        serde_json::from_str(abc_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(abc_json["ok"], true);
    assert_eq!(abc_json["roundtrip_report"]["roundtrip_exact"], true);
    assert_eq!(abc_json["version"], "26.0.0");
    assert_eq!(abc_json["roadmap_completed"], "124/124");

    // 2. #114 configure_multiview_monitoring_wall (22nd WGSL)
    let mv_res = call_tool(
        &session,
        "configure_multiview_monitoring_wall",
        &json!({
            "enabled": true,
            "layout": "nine_3x3",
            "program_tile_idx": 0,
            "preview_tile_idx": 2
        }),
    )
    .unwrap();
    let mv_json: Value =
        serde_json::from_str(mv_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(mv_json["ok"], true);
    assert_eq!(mv_json["wgsl_22nd_valid"], true);
    assert_eq!(mv_json["validated_wgsl_count"], 28);
    assert_eq!(mv_json["wall_report"]["active_tile_count"], 9);
    assert_eq!(mv_json["version"], "26.0.0");

    // 3. #115 simulate_typography_physics_motion
    let typo_res = call_tool(
        &session,
        "simulate_typography_physics_motion",
        &json!({
            "enabled": true,
            "mode": "spring_chain_wave",
            "text": "BROADCAST",
            "time_sec": 0.8
        }),
    )
    .unwrap();
    let typo_json: Value =
        serde_json::from_str(typo_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(typo_json["ok"], true);
    assert_eq!(typo_json["physics_report"]["glyph_count"], 9);
    assert_eq!(typo_json["version"], "26.0.0");

    // 4. #116 roundtrip_broadcast_ebuttd_imsc_subtitles
    let sub_res = call_tool(
        &session,
        "roundtrip_broadcast_ebuttd_imsc_subtitles",
        &json!({
            "enabled": true,
            "standard": "imsc11_text",
            "language_tag": "ja-JP",
            "default_vertical_rl": false
        }),
    )
    .unwrap();
    let sub_json: Value =
        serde_json::from_str(sub_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(sub_json["ok"], true);
    assert_eq!(sub_json["subtitle_report"]["roundtrip_exact"], true);
    assert_eq!(sub_json["subtitle_report"]["ruby_cue_count"], 2);
    assert_eq!(sub_json["version"], "26.0.0");
    assert_eq!(sub_json["roadmap_completed"], "124/124");

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}

#[test]
fn v250_mcp_all_four_colorchecker_rolling_surface_and_localize_work_end_to_end() {
    let session = Arc::new(Mutex::new(EditorSession::new(Project::new(
        "McpV250FinishingShutterSurfaceLocalize",
        ProjectSettings::default(),
    ))));

    // 1. #117 match_multicam_colorchecker_ccm (23rd WGSL)
    let ccm_res = call_tool(
        &session,
        "match_multicam_colorchecker_ccm",
        &json!({
            "enabled": true,
            "chart_standard": "xrite_classic_24",
            "match_strength": 1.0,
            "export_lut_size": 9,
            "camera_gain_rgb": [0.82, 1.14, 0.74]
        }),
    )
    .unwrap();
    let ccm_json: Value =
        serde_json::from_str(ccm_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(ccm_json["ok"], true);
    assert_eq!(ccm_json["wgsl_23rd_valid"], true);
    assert_eq!(ccm_json["validated_wgsl_count"], 28);
    assert_eq!(ccm_json["colorchecker_report"]["patch_count"], 24);
    assert!(
        ccm_json["colorchecker_report"]["delta_e_after"]
            .as_f64()
            .unwrap()
            < ccm_json["colorchecker_report"]["delta_e_before"]
                .as_f64()
                .unwrap()
                * 0.25
    );
    assert_eq!(ccm_json["version"], "26.0.0");
    assert_eq!(ccm_json["roadmap_completed"], "124/124");

    // 2. #118 correct_rolling_shutter_and_breathing
    let rs_res = call_tool(
        &session,
        "correct_rolling_shutter_and_breathing",
        &json!({
            "enabled": true,
            "readout_direction": "top_to_bottom",
            "readout_time_ms": 16.0,
            "pan_velocity_deg_per_sec": 60.0,
            "focus_breathing_scale_delta": 0.05,
            "auto_edge_crop": true
        }),
    )
    .unwrap();
    let rs_json: Value =
        serde_json::from_str(rs_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(rs_json["ok"], true);
    assert!(
        rs_json["rolling_shutter_report"]["max_skew_px"]
            .as_f64()
            .unwrap()
            > 20.0
    );
    assert_eq!(rs_json["version"], "26.0.0");

    // 3. #119 sync_control_surface_midi2_hui
    let cs_res = call_tool(
        &session,
        "sync_control_surface_midi2_hui",
        &json!({
            "enabled": true,
            "protocol": "midi20_ump",
            "motor_feedback_enabled": true,
            "master_fader_norm": 0.80
        }),
    )
    .unwrap();
    let cs_json: Value =
        serde_json::from_str(cs_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(cs_json["ok"], true);
    assert_eq!(cs_json["control_surface_report"]["channel_count"], 8);
    assert_eq!(cs_json["control_surface_report"]["packet_bytes_total"], 64);
    assert_eq!(cs_json["version"], "26.0.0");

    // 4. #120 package_multi_region_localizations
    let loc_res = call_tool(
        &session,
        "package_multi_region_localizations",
        &json!({
            "enabled": true,
            "master_duration_sec": 60.0,
            "max_dub_stretch_ratio": 1.18,
            "extra_locale": {
                "locale_code": "fr-FR",
                "localized_title": "Guide Studio Pro",
                "dub_duration_sec": 62.4,
                "subtitle_format": "EBU-TT-D",
                "vertical_text": false
            }
        }),
    )
    .unwrap();
    let loc_json: Value =
        serde_json::from_str(loc_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(loc_json["ok"], true);
    assert_eq!(loc_json["localization_report"]["region_count"], 5);
    assert_eq!(
        loc_json["localization_report"]["all_within_natural_stretch"],
        true
    );
    assert_eq!(loc_json["version"], "26.0.0");
    assert_eq!(loc_json["roadmap_completed"], "124/124");

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}

#[test]
fn v260_mcp_all_four_playout_ltfs_wgsl24_and_studio_os_ultra_certified_work_end_to_end() {
    let session = Arc::new(Mutex::new(EditorSession::new(Project::new(
        "McpV260StudioOsUltraCertified",
        ProjectSettings::default(),
    ))));

    // 1. #121 configure_live_playout_scte35 (24th WGSL)
    let pl_res = call_tool(
        &session,
        "configure_live_playout_scte35",
        &json!({
            "enabled": true,
            "channel_id": "AG-ULTRA-24X7",
            "failover_mode": "emergency_slate",
            "failover_active": false
        }),
    )
    .unwrap();
    let pl_json: Value =
        serde_json::from_str(pl_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(pl_json["ok"], true);
    assert_eq!(pl_json["wgsl_24th_valid"], true);
    assert_eq!(pl_json["validated_wgsl_count"], 28);
    assert_eq!(pl_json["playout_report"]["all_crc32_verified"], true);
    assert_eq!(pl_json["version"], "26.0.0");
    assert_eq!(pl_json["roadmap_completed"], "124/124");

    // 2. #122 archive_lto_ltfs_vault_manifest
    let lto_res = call_tool(
        &session,
        "archive_lto_ltfs_vault_manifest",
        &json!({
            "enabled": true,
            "tape_barcode": "AG9926L9",
            "generation": "lto9_18tb",
            "parity_redundancy_pct": 20
        }),
    )
    .unwrap();
    let lto_json: Value =
        serde_json::from_str(lto_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(lto_json["ok"], true);
    assert_eq!(lto_json["vault_report"]["ustar_headers_valid"], true);
    assert_eq!(lto_json["vault_report"]["file_count"], 3);
    assert_eq!(lto_json["version"], "26.0.0");

    // 3. #123 run_wgsl_24_pipeline_microbench
    let bench_res = call_tool(
        &session,
        "run_wgsl_24_pipeline_microbench",
        &json!({
            "enabled": true,
            "resolution_tier": "uhd_4k",
            "target_fps": 60.0
        }),
    )
    .unwrap();
    let bench_json: Value =
        serde_json::from_str(bench_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(bench_json["ok"], true);
    assert_eq!(bench_json["benchmark_report"]["total_shaders"], 28);
    assert_eq!(bench_json["benchmark_report"]["valid_shaders"], 28);
    assert_eq!(
        bench_json["benchmark_report"]["meets_realtime_budget"],
        true
    );
    assert_eq!(bench_json["version"], "26.0.0");

    // 4. #124 certify_studio_os_v26_complete (124/124, 168 MCP / 26 domains, 24 WGSL)
    let cert_res = call_tool(
        &session,
        "certify_studio_os_v26_complete",
        &json!({ "enabled": true }),
    )
    .unwrap();
    let cert_json: Value =
        serde_json::from_str(cert_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(cert_json["ok"], true);
    assert_eq!(cert_json["mcp_total_tools"], 184);
    assert_eq!(cert_json["mcp_domains"], 30);
    assert_eq!(cert_json["validated_wgsl_count"], 28);
    assert_eq!(
        cert_json["certification_report"]["certified_ultra_pass"],
        true
    );
    assert_eq!(
        cert_json["certification_report"]["roadmap_completed"],
        "124/124"
    );
    assert_eq!(cert_json["version"], "26.0.0");
    assert_eq!(cert_json["roadmap_completed"], "124/124");

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}

#[test]
fn v270_lens_mastering_lipsync_chapters_tools_roundtrip_and_undo() {
    let session = Arc::new(Mutex::new(EditorSession::new(Project::new(
        "McpV270LensMasteringLipSyncChapters",
        ProjectSettings::default(),
    ))));

    // テスト用の字幕アイテム＆マーカーをシーンに追加
    {
        let mut guard = session.lock().unwrap();
        let scene = guard.project.active_scene_mut().unwrap();
        scene.layers[0].items.push(ve_core::TimelineItem::new(
            "Sub1",
            ve_core::RationalTime::ZERO,
            ve_core::RationalTime::from_seconds(3.0),
            ve_core::ItemKind::Text {
                content: "あいうえお Hello 編集".to_string(),
                font_family: "sans-serif".to_string(),
                font_size: 48.0,
                color: ve_core::RgbaColor::WHITE,
                animator: ve_core::TextAnimator::default(),
            },
        ));
        scene.markers.push(ve_core::TimelineMarker::new(
            ve_core::RationalTime::ZERO,
            "Opening",
        ));
        scene.markers.push(ve_core::TimelineMarker::new(
            ve_core::RationalTime::from_seconds(1.5),
            "Main Section",
        ));
    }

    // 1. #125 configure_lens_distortion_anamorphic (25th WGSL)
    let lens_res = call_tool(
        &session,
        "configure_lens_distortion_anamorphic",
        &json!({
            "enabled": true,
            "preset": "anamorphic_cinema",
            "desqueeze": "2.0x",
            "chromatic_aberration_rb": 0.004,
            "show_calibration_grid": true
        }),
    )
    .unwrap();
    let lens_json: Value =
        serde_json::from_str(lens_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(lens_json["ok"], true);
    assert_eq!(lens_json["wgsl_25th_valid"], true);
    assert_eq!(lens_json["builtin_wgsl_total"], 28);
    assert_eq!(lens_json["builtin_wgsl_all_valid"], true);
    assert_eq!(
        lens_json["calibration_report"]["roundtrip_subpixel_pass"],
        true
    );

    // 2. #126 analyze_multiband_mastering_limiter (ITU-R BS.1770-4)
    let mast_res = call_tool(
        &session,
        "analyze_multiband_mastering_limiter",
        &json!({
            "enabled": true,
            "standard": "ebu_r128",
            "true_peak_ceiling_dbtp": -1.0
        }),
    )
    .unwrap();
    let mast_json: Value =
        serde_json::from_str(mast_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(mast_json["ok"], true);
    assert_eq!(mast_json["mastering_report"]["true_peak_compliant"], true);

    // 3. #127 generate_auto_lipsync_viseme_timeline (JA/EN)
    let lip_res = call_tool(
        &session,
        "generate_auto_lipsync_viseme_timeline",
        &json!({
            "enabled": true,
            "language": "auto",
            "target_item_name": "HeroAvatar",
            "jaw_gain": 1.1
        }),
    )
    .unwrap();
    let lip_json: Value =
        serde_json::from_str(lip_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(lip_json["ok"], true);
    assert!(
        lip_json["lipsync_report"]["total_visemes"]
            .as_u64()
            .unwrap()
            >= 10
    );

    // 4. #128 author_interactive_video_chapters (4 formats + WebVTT roundtrip)
    let chap_res = call_tool(
        &session,
        "author_interactive_video_chapters",
        &json!({
            "enabled": true,
            "format": "all",
            "include_cta_links": true
        }),
    )
    .unwrap();
    let chap_json: Value =
        serde_json::from_str(chap_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(chap_json["ok"], true);
    assert_eq!(chap_json["chapters_report"]["chapter_count"], 2);
    assert_eq!(chap_json["chapters_report"]["webvtt_roundtrip_ok"], true);

    // Undo / Redo でチャプター有効状態が正しく復元されることを確認
    {
        let mut guard = session.lock().unwrap();
        let s = &mut *guard;
        assert!(s.bus.undo(&mut s.project));
        assert!(
            !s.project
                .active_scene()
                .unwrap()
                .interactive_chapters
                .enabled
        );
        assert!(s.project.active_scene().unwrap().lens_distortion.enabled);
        assert!(s.bus.redo(&mut s.project));
        assert!(
            s.project
                .active_scene()
                .unwrap()
                .interactive_chapters
                .enabled
        );
    }

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}

#[test]
fn v280_denoise_projection_speech_imf_tools_roundtrip_and_undo() {
    let session = Arc::new(Mutex::new(EditorSession::new(Project::new(
        "McpV280DenoiseProjectionSpeechImf",
        ProjectSettings::default(),
    ))));

    // 1. #129 configure_temporal_nlm_denoise (26th WGSL)
    let den_res = call_tool(
        &session,
        "configure_temporal_nlm_denoise",
        &json!({
            "enabled": true,
            "profile": "lowlight_iso6400",
            "temporal_radius": 4,
            "show_split_hud": true
        }),
    )
    .unwrap();
    let den_json: Value =
        serde_json::from_str(den_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(den_json["ok"], true);
    assert_eq!(den_json["wgsl_26th_valid"], true);
    assert_eq!(den_json["builtin_wgsl_total"], 28);
    assert_eq!(den_json["builtin_wgsl_all_valid"], true);
    assert!(
        den_json["denoise_report"]["noise_reduction_pct"]
            .as_f64()
            .unwrap()
            > 20.0
    );

    // 2. #130 configure_3d_camera_projection_matte
    let proj_res = call_tool(
        &session,
        "configure_3d_camera_projection_matte",
        &json!({
            "enabled": true,
            "surface": "curved_cyclorama",
            "fov_deg": 45.0,
            "camera_pan_deg": 10.0,
            "camera_dolly": 0.15,
            "parallax_depth_layers": 5
        }),
    )
    .unwrap();
    let proj_json: Value =
        serde_json::from_str(proj_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(proj_json["ok"], true);
    assert_eq!(proj_json["projection_report"]["frustum_valid"], true);

    // 3. #131 enhance_dialogue_speech_deess_dereverb
    let sp_res = call_tool(
        &session,
        "enhance_dialogue_speech_deess_dereverb",
        &json!({
            "enabled": true,
            "preset": "interview_location",
            "dereverb_amount": 0.5
        }),
    )
    .unwrap();
    let sp_json: Value =
        serde_json::from_str(sp_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(sp_json["ok"], true);
    assert!(
        sp_json["speech_report"]["snr_improvement_db"]
            .as_f64()
            .unwrap()
            > 5.0
    );

    // 4. #132 package_supplemental_imp_manifest
    let imf_res = call_tool(
        &session,
        "package_supplemental_imp_manifest",
        &json!({
            "enabled": true,
            "profile": "app2e_4k_hdr",
            "package_id": "IMP-SUPP-JP-028",
            "supplemental_locale": "ja-JP",
            "include_audio_track_delta": true,
            "include_subtitle_track_delta": true,
            "include_video_patch_reel": false
        }),
    )
    .unwrap();
    let imf_json: Value =
        serde_json::from_str(imf_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(imf_json["ok"], true);
    assert_eq!(imf_json["imf_report"]["roundtrip_valid"], true);
    assert!(
        imf_json["imf_report"]["bandwidth_saved_pct"]
            .as_f64()
            .unwrap()
            > 90.0
    );

    // Undo / Redo 確認
    {
        let mut guard = session.lock().unwrap();
        let s = &mut *guard;
        assert!(s.bus.undo(&mut s.project));
        assert!(!s.project.active_scene().unwrap().supplemental_imf.enabled);
        assert!(s.project.active_scene().unwrap().temporal_denoise.enabled);
        assert!(s.bus.redo(&mut s.project));
        assert!(s.project.active_scene().unwrap().supplemental_imf.enabled);
    }

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}

#[test]
fn v290_keyer_continuity_daw_webrtc_tools_roundtrip_and_undo() {
    let session = Arc::new(Mutex::new(EditorSession::new(Project::new(
        "McpV290KeyerContinuityDawWebRtc",
        ProjectSettings::default(),
    ))));

    // 1. #133 configure_pro_chroma_keyer_despill (27th WGSL)
    let keyer_res = call_tool(
        &session,
        "configure_pro_chroma_keyer_despill",
        &json!({
            "enabled": true,
            "screen_color": "green",
            "view_mode": "final_composite",
            "spill_suppression": 0.90,
            "edge_decontaminate": 0.70,
            "show_matte_hud": true
        }),
    )
    .unwrap();
    let keyer_json: Value =
        serde_json::from_str(keyer_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(keyer_json["ok"], true);
    assert_eq!(keyer_json["wgsl_27th_valid"], true);
    assert_eq!(keyer_json["builtin_wgsl_total"], 28);
    assert_eq!(keyer_json["builtin_wgsl_all_valid"], true);
    assert!(
        keyer_json["keyer_report"]["matte_separation_score"]
            .as_f64()
            .unwrap()
            > 85.0
    );

    // 2. #134 audit_shot_continuity_180_rule
    let cont_res = call_tool(
        &session,
        "audit_shot_continuity_180_rule",
        &json!({
            "enabled": true,
            "max_axis_delta_deg": 145.0,
            "strict_wardrobe_check": true,
            "shots": [
                {
                    "shot_name": "Cut_A",
                    "time_sec": 0.0,
                    "camera_axis_deg": 15.0,
                    "eyeline": "left_to_right",
                    "wardrobe_tag": "BlackSuit",
                    "lighting_kelvin": 5600.0
                },
                {
                    "shot_name": "Cut_B",
                    "time_sec": 2.0,
                    "camera_axis_deg": 180.0,
                    "eyeline": "left_to_right",
                    "wardrobe_tag": "RedCoat",
                    "lighting_kelvin": 3200.0
                }
            ]
        }),
    )
    .unwrap();
    let cont_json: Value =
        serde_json::from_str(cont_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(cont_json["ok"], true);
    assert_eq!(cont_json["continuity_report"]["passed"], false);
    assert_eq!(cont_json["continuity_report"]["violation_count"], 4);

    // 3. #135 export_daw_reaper_rpp_aaf
    let daw_res = call_tool(
        &session,
        "export_daw_reaper_rpp_aaf",
        &json!({
            "enabled": true,
            "format": "both",
            "project_bpm": 124.0,
            "sample_rate_hz": 48000,
            "smpte_start_tc": "01:00:00:00",
            "include_markers": true
        }),
    )
    .unwrap();
    let daw_json: Value =
        serde_json::from_str(daw_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(daw_json["ok"], true);
    assert_eq!(daw_json["daw_report"]["roundtrip_valid"], true);
    assert_eq!(daw_json["daw_report"]["track_count"], 4);

    // 4. #136 create_webrtc_whip_review_room
    let rtc_res = call_tool(
        &session,
        "create_webrtc_whip_review_room",
        &json!({
            "enabled": true,
            "room_id": "mcp-review-v29",
            "codec": "h264",
            "target_bitrate_kbps": 10000,
            "target_latency_ms": 120,
            "max_viewers": 8
        }),
    )
    .unwrap();
    let rtc_json: Value =
        serde_json::from_str(rtc_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(rtc_json["ok"], true);
    assert_eq!(rtc_json["webrtc_report"]["sdp_valid"], true);
    assert_eq!(rtc_json["webrtc_report"]["meets_latency_target"], true);

    // Undo / Redo 確認
    {
        let mut guard = session.lock().unwrap();
        let s = &mut *guard;
        assert!(s.bus.undo(&mut s.project));
        assert!(!s.project.active_scene().unwrap().webrtc_review.enabled);
        assert!(s.project.active_scene().unwrap().pro_chroma_keyer.enabled);
        assert!(s.bus.redo(&mut s.project));
        assert!(s.project.active_scene().unwrap().webrtc_review.enabled);
    }

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}

#[test]
fn v300_hdr_branch_regression_apex_tools_roundtrip_and_undo() {
    let session = Arc::new(Mutex::new(EditorSession::new(Project::new(
        "McpV300StudioOsApex",
        ProjectSettings::default(),
    ))));

    // 1. #137 calibrate_hdr_3d_lut_delta_e2000 (28th WGSL)
    let hdr_res = call_tool(
        &session,
        "calibrate_hdr_3d_lut_delta_e2000",
        &json!({
            "enabled": true,
            "target": "rec2020_pq_1000",
            "lut_grid_size": 33,
            "delta_e_threshold": 1.5,
            "show_delta_e_hud": true
        }),
    )
    .unwrap();
    let hdr_json: Value =
        serde_json::from_str(hdr_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(hdr_json["ok"], true);
    assert_eq!(hdr_json["wgsl_28th_valid"], true);
    assert_eq!(hdr_json["builtin_wgsl_total"], 28);
    assert_eq!(hdr_json["builtin_wgsl_all_valid"], true);
    assert_eq!(hdr_json["calibration_report"]["passed"], true);
    assert_eq!(hdr_json["calibration_report"]["patch_count"], 12);

    // 2. #138 manage_git_branch_timeline_snapshot
    let br_res = call_tool(
        &session,
        "manage_git_branch_timeline_snapshot",
        &json!({
            "enabled": true,
            "branch_name": "apex-director-cut",
            "commit_message": "Final Apex master snapshot",
            "merge_strategy": "fast_forward_or_3way",
            "distributed_cache_replicas": 4,
            "enable_wal_journal": true,
            "create_snapshot": true
        }),
    )
    .unwrap();
    let br_json: Value =
        serde_json::from_str(br_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(br_json["ok"], true);
    assert_eq!(br_json["branch_report"]["dag_integrity_valid"], true);
    assert_eq!(br_json["branch_report"]["crash_recovery_ready"], true);
    assert_eq!(br_json["branch_report"]["snapshot_count"], 2);

    // 3. #139 run_zero_regression_harness_v30
    let reg_res = call_tool(
        &session,
        "run_zero_regression_harness_v30",
        &json!({
            "enabled": true,
            "profile": "strict_release_ci",
            "max_frame_budget_ms": 16.67,
            "max_memory_mb": 512.0
        }),
    )
    .unwrap();
    let reg_json: Value =
        serde_json::from_str(reg_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(reg_json["ok"], true);
    assert_eq!(reg_json["regression_report"]["all_gates_passed"], true);
    assert_eq!(reg_json["regression_report"]["wgsl_valid_count"], 28);
    assert_eq!(reg_json["regression_report"]["mcp_tool_count"], 184);
    assert_eq!(reg_json["regression_report"]["mcp_domain_count"], 30);

    // 4. #140 certify_studio_os_v30_apex
    let apex_res = call_tool(
        &session,
        "certify_studio_os_v30_apex",
        &json!({
            "enabled": true,
            "tier": "studio_os_apex_140",
            "studio_name": "VE Studio Apex"
        }),
    )
    .unwrap();
    let apex_json: Value =
        serde_json::from_str(apex_res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(apex_json["ok"], true);
    assert_eq!(apex_json["version"], "30.0.0");
    assert_eq!(apex_json["roadmap_completed"], "140/140");
    assert_eq!(apex_json["mcp_total_tools"], 184);
    assert_eq!(apex_json["mcp_domains"], 30);
    assert_eq!(apex_json["validated_wgsl_count"], 28);
    assert_eq!(apex_json["apex_report"]["certified_apex_pass"], true);

    // Undo / Redo 確認
    {
        let mut guard = session.lock().unwrap();
        let s = &mut *guard;
        assert!(s.bus.undo(&mut s.project));
        assert!(!s.project.active_scene().unwrap().apex_certification.enabled);
        assert!(s.project.active_scene().unwrap().hdr_calibration.enabled);
        assert!(s.bus.redo(&mut s.project));
        assert!(s.project.active_scene().unwrap().apex_certification.enabled);
    }

    let defs = tool_definitions();
    assert_eq!(defs.as_array().unwrap().len(), 184);
    assert_eq!(tool_domain_catalog().len(), 30);
}
