# Changelog

## [30.0.0] - 2026-12-22

**v30.0「Studio OS Apex Edition」（#137〜#140）** を実装し、**ロードマップ全 140/140 項目を完全達成** しました（**全 184 MCP ツール / 30 ドメイン・全 28 本組み込み WGSL シェーダー**・Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更）。

### #137 ハードウェア HDR キャリブレーション＆3D LUT 検証レポート（第 28 WGSL Delta-E 2000 Verifier）
* `ve-core` / `ve-render`: `v300_hdr_branch_regression_apex` / `v300_render` — `HdrCalibrationConfig` / `HdrMasteringTarget`（Rec.2020 PQ 1000 / PQ 4000 / HLG 1000 / DCI-P3 D65）（`Scene::hdr_calibration` / `EditCommand::SetHdrCalibration`）、ISO/CIE 11664-6 厳密 CIEDE2000 色差算出 `ciede2000_delta_e`・12 パッチ検証＆LUT SHA-256 署名 `evaluate_hdr_lut_calibration_v300`、**第 28 本目の組み込み WGSL Compute シェーダー `HDR_DELTAE2000_V300_WGSL`**（全 28 本 Naga 静的検証済）、および決定論 HDR キャリブレーション＆ΔE2000 HUD パス `apply_hdr_calibration_v300_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Color Hub 内「🎯 ハードウェア HDR キャリブレーション＆3D LUT ΔE2000 検証 (#137)」タブ、MCP `calibrate_hdr_3d_lut_delta_e2000` ツールを追加

### #138 クラッシュレス分散キャッシュ＆プロジェクトスナップショット Git-like ブランチタイムライン
* `ve-core` / `ve-render`: `BranchTimelineConfig` / `TimelineSnapshotNode` / `BranchMergeStrategy`（`Scene::branch_timeline` / `EditCommand::SetBranchTimeline`）、コンテンツアドレス SHA-256 スナップショット生成 `create_timeline_snapshot`・DAG 親リンク整合性＆WAL 分散キャッシュ検証 `verify_branch_timeline_dag`、およびブランチ＆キャッシュ HUD パス `apply_branch_timeline_hud_pass` を統合
* `ve-app` / `ve-mcp`: Edit Hub 内「🌿 Git-like ブランチタイムライン＆クラッシュレス分散キャッシュ (#138)」タブ、MCP `manage_git_branch_timeline_snapshot` ツールを追加

### #139 全 28 WGSL ＆ 184 MCP ツール・パフォーマンス回帰自動ゲート（Zero-Regression Harness）
* `ve-core` / `ve-render`: `ZeroRegressionConfig` / `RegressionGateProfile`（StrictReleaseCi / Realtime4k60Budget / Archive8k30Budget）（`Scene::zero_regression` / `EditCommand::SetZeroRegression`）、全 28 WGSL・全 184 MCP / 30 ドメイン・フレーム/メモリ予算を一括ゲート判定する `evaluate_zero_regression_harness`、および自動ゲート PASS HUD パス `apply_zero_regression_hud_pass` を統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「🛡 全 28 WGSL ＆ 184 MCP パフォーマンス回帰自動ゲート (#139)」タブ、MCP `run_zero_regression_harness_v30` ツールを追加

### #140 Studio OS v30.0 Apex 完全認定スイート（140/140・全 28 WGSL・全 184 MCP ツール）
* `ve-core` / `ve-render`: `ApexCertificationConfig` / `ApexCertificationTier`（StudioOsApex140 / BroadcastMasterApex / CinemaFinishingApex）（`Scene::apex_certification` / `EditCommand::SetApexCertification`）、140/140 ロードマップ完全達成証明書 SHA-256 発行 `evaluate_studio_os_v30_apex_certification`、およびゴールド認定バッジ HUD パス `apply_apex_certification_hud_pass` を統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「👑 Studio OS v30.0 Apex 完全認定スイート (#140)」タブ、MCP `certify_studio_os_v30_apex` ツール（第 30 ドメイン `v300_hdr_branch_regression_apex`・**全 184 MCP ツール / 30 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v300_hdr_branch_regression_and_apex_certified` を追加

## [29.0.0] - 2026-12-22

**v29.0「Pro Chroma Keyer, Continuity AI, DAW Interchange & WebRTC Review」（#133〜#136）** を実装しました（累計 **136/140 項目完了・全 180 MCP ツール / 29 ドメイン・全 27 本組み込み WGSL シェーダー**・Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更）。

### #133 リアルタイム・グリーンスクリーン・スピル抑制＆エッジデコンタミネーション（第 27 WGSL）
* `ve-core` / `ve-render`: `v290_keyer_continuity_daw_webrtc` / `v290_render` — `ProChromaKeyerConfig` / `ChromaScreenColor`（Green / Blue / Custom）/ `ProKeyerViewMode`（FinalComposite / AlphaMatte / SpillMap / StatusOverlay）（`Scene::pro_chroma_keyer` / `EditCommand::SetProChromaKeyer`）、色差マット＆補色スピル抑制＆エッジ色境界デコンタミネーション `evaluate_pro_keyer_pixel` / `evaluate_pro_chroma_keyer_quality`、**第 27 本目の組み込み WGSL Compute シェーダー `PRO_CHROMA_KEYER_V290_WGSL`**（全 27 本 Naga 静的検証済）、および決定論クロマキー＆品質 HUD パス `apply_pro_chroma_keyer_v290_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🟩 プロ・クロマキーヤー＆スピル抑制／エッジデコンタミ (#133)」タブ、MCP `configure_pro_chroma_keyer_despill` ツールを追加

### #134 AI ショット連続性チェッカー＆180 度ルール・視線・衣装コンティニュイティ監査
* `ve-core` / `ve-render`: `ShotContinuityConfig` / `ContinuityShotEntry` / `EyelineDirection` / `ContinuityViolationKind`（`Scene::shot_continuity` / `EditCommand::SetShotContinuity`）、隣接カット間の 180 度ルール違反・アイライン不一致・衣装タグ変化・照明色温度ジャンプを一括監査する `audit_shot_continuity`、および連続性スコア HUD パス `apply_shot_continuity_hud_pass` を統合
* `ve-app` / `ve-mcp`: AI & Collab Hub 内「🎬 AI ショット連続性チェッカー＆180度ルール／視線・衣装監査 (#134)」タブ、MCP `audit_shot_continuity_180_rule` ツールを追加

### #135 タイムコード同期マルチトラック MIDI / DAW 連携（Reaper `.rpp` / AAF 拡張交換）
* `ve-core` / `ve-render`: `DawInterchangeConfig` / `DawExchangeFormat`（Both / ReaperRpp / AafXmlExt）（`Scene::daw_interchange` / `EditCommand::SetDawInterchange`）、タイムラインのトラック・クリップ・マーカー・BPM テンポマップから REAPER `.rpp` ＆ 拡張 AAF-XML を生成しパーサー往復検証する `export_daw_interchange_bundle` / `parse_reaper_rpp_tracks`、および DAW 同期ステータス HUD パス `apply_daw_interchange_hud_pass` を統合
* `ve-app` / `ve-mcp`: Audio Hub 内「🎹 タイムコード同期 DAW / MIDI 交換（Reaper .rpp ＆ 拡張 AAF-XML）(#135)」タブ、MCP `export_daw_reaper_rpp_aaf` ツールを追加

### #136 低遅延 WebRTC / WHIP ライブプレビュー＆リモートクライアント試写ルーム
* `ve-core` / `ve-render`: `WebRtcReviewConfig` / `WebRtcVideoCodec`（H.264 / AV1 / VP9）（`Scene::webrtc_review` / `EditCommand::SetWebRtcReview`）、RFC 8829 / WHIP 準拠 SDP Offer・DTLS SHA-256 フィンガープリント・ガラス間遅延バジェット検証 `build_whip_sdp_offer` / `verify_whip_sdp_offer`、および LIVE レイテンシ HUD パス `apply_webrtc_review_hud_pass` を統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「📡 低遅延 WebRTC / WHIP ライブプレビュー＆リモート試写ルーム (#136)」タブ、MCP `create_webrtc_whip_review_room` ツール（第 29 ドメイン `v290_keyer_continuity_daw_webrtc`・**全 180 MCP ツール / 29 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v290_keyer_continuity_daw_and_webrtc` を追加

## [28.0.0] - 2026-12-22

**v28.0「Cinema Denoise, 3D Projection, Speech Enhancer & Supplemental IMF」（#129〜#132）** を実装しました（累計 **132/140 項目完了・全 176 MCP ツール / 28 ドメイン・全 26 本組み込み WGSL シェーダー**・Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更）。

### #129 時間軸デノイズ＆フィルムデグレインフィルタ（Temporal NLM / Wavelet Denoiser & 第 26 WGSL）
* `ve-core` / `ve-render`: `v280_denoise_projection_speech_imf` / `v280_render` — `TemporalDenoiseConfig` / `DenoiseProfile`（ISO 800 / ISO 6400 / 35mm Degrain / Animation / Custom）（`Scene::temporal_denoise` / `EditCommand::SetTemporalDenoise`）、2D ラプラシアン MAD ノイズ推定 `estimate_noise_sigma_mad`・品質ベンチ `evaluate_temporal_denoise_report`、**第 26 本目の組み込み WGSL Compute シェーダー `TEMPORAL_DENOISE_V280_WGSL`**（全 26 本 Naga 静的検証済）、およびエッジ保存 YCbCr デノイズパス `apply_temporal_denoise_v280_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🧼 時間軸 NLM/ウェーブレットデノイズ＆フィルムデグレイン (#129)」タブ、MCP `configure_temporal_nlm_denoise` ツールを追加

### #130 3D カメラプロジェクション＆マットペインティング・パララックス合成
* `ve-core` / `ve-render`: `CameraProjectionConfig` / `ProjectionSurfaceKind`（MultiPlane / FlatBackdrop / CurvedCyclorama / BoxRoomCorner）（`Scene::camera_projection` / `EditCommand::SetCameraProjection`）、多層深度視差投影 `project_camera_parallax_uv`・35mm 換算焦点距離＆推奨オーバースキャン診断 `evaluate_camera_projection_parallax`、および多層パララックス＆視野錐台 HUD パス `apply_camera_projection_v280_pass` を統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🎥 3D カメラプロジェクション＆マットペインティング・パララックス (#130)」タブ、MCP `configure_3d_camera_projection_matte` ツールを追加

### #131 対話・ナレーション自動ノイズ除去＆デエッサー／デリバーブ（Spectral Speech Enhancer）
* `ve-core` / `ve-render`: `SpeechEnhancerConfig` / `SpeechEnhancePreset`（Podcast / Interview / Broadcast / Aggressive / Custom）（`Scene::speech_enhancer` / `EditCommand::SetSpeechEnhancer`）、ハイパス＋環境ノイズ減衰＋5〜9kHz サイドチェイン De-Esser＋残響テール抑圧 De-Reverb `process_spectral_speech_enhancer`、および SNR/GR メーター HUD パス `apply_speech_enhancer_hud_pass` を統合
* `ve-app` / `ve-mcp`: Audio Hub 内「🎙 対話・ナレーション自動ノイズ除去＆デエッサー／デリバーブ (#131)」タブ、MCP `enhance_dialogue_speech_deess_dereverb` ツールを追加

### #132 マルチフォーマット納品プリセット＆IMF/CPL 差分パッケージング（Supplemental IMP）
* `ve-core` / `ve-render`: `SupplementalImfConfig` / `ImfApplicationProfile`（App#2E 4K HDR / App#2 HD SDR / App#4 Archival / App#5 ACES）（`Scene::supplemental_imf` / `EditCommand::SetSupplementalImf`）、SMPTE ST 2067-2 準拠 Supplemental CPL / ASSETMAP / PKL XML + SHA-256 ダイジェスト生成＆往復検証 `build_supplemental_imp_manifest` / `verify_supplemental_imp_roundtrip`、および帯域削減バッジ HUD パス `apply_supplemental_imf_hud_pass` を統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「📦 IMF/CPL 差分パッケージング（Supplemental IMP）(#132)」タブ、MCP `package_supplemental_imp_manifest` ツール（第 28 ドメイン `v280_denoise_projection_speech_imf`・**全 176 MCP ツール / 28 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v280_denoise_projection_speech_and_supplemental_imf` を追加

## [27.0.0] - 2026-12-15

**v27.0「Finishing VFX, Pro Mastering, Auto Lip-Sync & Interactive Chapters」（#125〜#128）** を実装し、ロードマップを v30.0（全 140 項目）へ拡張しました（累計 **128/140 項目完了・全 172 MCP ツール / 27 ドメイン・全 25 本組み込み WGSL シェーダー**・Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更）。

### #125 Brown-Conrady レンズ歪み補正＆アナモルフィック光学キャリブレーション（第 25 WGSL）
* `ve-core` / `ve-render`: `v270_lens_mastering_lipsync_chapters` / `v270_render` — `LensDistortionConfig` / `AnamorphicDesqueeze`（1.0x〜2.0x）/ `LensCalibrationPreset`（`Scene::lens_distortion` / `EditCommand::SetLensDistortion`）、Brown-Conrady 放射/接線歪み＋Newton-Raphson 逆歪み（Redistort）＋9×9 サブピクセル往復検証 `evaluate_lens_calibration_roundtrip`、**第 25 本目の組み込み WGSL Compute シェーダー `LENS_DISTORTION_V270_WGSL`**（全 25 本 Naga 静的検証済）、および決定論バイリニア＆R/B 色収差パス `apply_lens_distortion_v270_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🔭 レンズ歪み補正＆アナモルフィック光学 (#125)」タブ、MCP `configure_lens_distortion_anamorphic` ツールを追加

### #126 プロ・マスタリング 3 バンドコンプ＆4x True-Peak リミッタ (ITU-R BS.1770-4)
* `ve-core` / `ve-render`: `MasteringDynamicsConfig` / `MasteringTargetStandard`（EBU R128 / YouTube / Cinema / Podcast / Club）/ `MultibandBandSpec`（`Scene::mastering_dynamics` / `EditCommand::SetMasteringDynamics`）、Linkwitz-Riley 3 バンド分割＋4x Catmull-Rom 補間 True-Peak 検出＆ブリックウォールリミッタ `process_multiband_and_true_peak_limiter`、および GR＆dBTP メーター HUD パス `apply_mastering_dynamics_hud_pass` を統合
* `ve-app` / `ve-mcp`: Audio Hub 内「🎚 プロ・マスタリング 3 バンドコンプ＆True-Peak リミッタ (#126)」タブ、MCP `analyze_multiband_mastering_limiter` ツールを追加

### #127 JA/EN 自動リップシンク音素タイムライン＆Viseme キーフレーム焼き込み
* `ve-core` / `ve-render`: `AutoLipSyncConfig` / `VisemeKind`（7 クラス SIL/AA/IY/UW/EH/OW/MBP）/ `LipSyncLanguage`（`Scene::auto_lipsync` / `EditCommand::SetAutoLipSync`）、日本語かな・漢字・英語テキストからの決定論音素アライメント＆共調音（Coarticulation）平滑化 `extract_viseme_timeline_from_scene`、および口形ライブ HUD パス `apply_auto_lipsync_viseme_hud_pass` を統合
* `ve-app` / `ve-mcp`: AI & Collab Hub 内「👄 自動リップシンク音素タイムライン＆Viseme (#127)」タブ、MCP `generate_auto_lipsync_viseme_timeline` ツールを追加

### #128 インタラクティブ動画チャプター一括オーサリング (YouTube / WebVTT / FFMETADATA1 / Podcast JSON v1.2)
* `ve-core` / `ve-render`: `InteractiveChapterConfig` / `ChapterExportFormat`（`Scene::interactive_chapters` / `EditCommand::SetInteractiveChapters`）、タイムラインマーカーから 4 フォーマットを一括生成＆WebVTT パーサー往復検証 `author_interactive_chapters` / `parse_webvtt_chapters`、および進行バー HUD パス `apply_interactive_chapter_hud_pass` を統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「📑 インタラクティブ動画チャプター一括オーサリング (#128)」タブ、MCP `author_interactive_video_chapters` ツール（第 27 ドメイン `v270_lens_mastering_lipsync_chapters`・**全 172 MCP ツール / 27 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v270_lens_mastering_lipsync_and_interactive_chapters` を追加

## [26.1.1] - 2026-12-10

* 実機 GUI 試運転フィードバック修正：初期サンプル再生ヘッドを `2.0s`（Frame 120）に設定して起動直後から字幕を鮮明表示、プレビュー Transform Gizmo の CJK 全角/ASCII 半角幅推定を精緻化、コマンドパレット `#61` / `#77` の WGSL 本数表記を最新化

## [26.1.0] - 2026-12-09

**v26.1「UI/UX Overhaul」** — 実機運用時の視認性・操作性・多言語対応を全面的に改善しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更）。

* **日本語 / CJK システムフォント自動登録 (`setup_cjk_system_fonts`)**: Windows 11（Yu Gothic / Meiryo）・macOS（Hiragino Sans）・Linux（Noto Sans CJK / IPA）標準フォントを `egui::FontDefinitions` へ自動フォールバック登録し、日本語 UI の文字化け（豆腐表示）を解消
* **Studio Hub 2 カラム Master-Detail 刷新 (`v70_studio_hub`)**: デフォルトサイズを `1040×700` へ拡張し、左サイドバー（Hub 内リアルタイム絞り込み検索＋縦スクロール一覧・件数バッジ）＋右フル高さ詳細ペイン構成へ刷新（VFX 38 ツール・Deliver 26 ツールでも見切れゼロ）
* **翻訳キー欠落修正 ＆ 日英 i18n 拡充 (`ve-core/settings`, `ve-app`)**: 空ボタン化していた `mixer_title` / `delivery_title` / `registry_title` を補完し、トップバー・ドックタブ・MCP パネルを含む全主要 UI キーの日英テストを整備
* **トップバー整理 ＆ 下部スリムステータスバー新設 (`main.rs`)**: プロジェクト操作を `📁 ファイル` メニューへ集約し、プロキシ・RAM 先読み・フレームプール・MCP 稼働状態を下部ステータスバーへ分離して編集キャンバス面積を拡大
* **`Ctrl+S` 保存 ＆ `EditorKeymap` タイムライン完全連動 (`timeline/mod.rs`, `v70_studio_hub.rs`)**: `Ctrl+S` 保存・`Ctrl+Shift+S` スコープ切替を追加し、AviUtl2 / Premiere / DaVinci / AfterEffects / カスタム JSON キーマップをタイムライン操作へ動的反映（Premiere プリセットの `Ctrl+K` 分割とコマンドパレット競合も自動回避）
* **インスペクタ MCP 欄の折り畳み化 ＆ バージョン表記統一**: `Pane::Inspector` 最上部の MCP 接続情報を `CollapsingHeader`（既定閉）へ変更し、アプリタイトル・ツールチップを `v26.1.0 Ultra` へ統一

## [26.0.0] - 2026-12-08

**v26.0「Studio OS Ultra — Zero-Downtime Live Play-Out, Archival Vault 2.0 & Complete Benchmark Suite」（#121〜#124）** を実装し、**ロードマップ全 124/124 項目（100%）完全達成・全 168 MCP ツール / 26 ドメイン・全 24 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #121 24/7 無停止オートメーション・プレイアウト（SCTE-35 広告挿入＆フェイルセーフ緊急差し替え＆第 24 WGSL）
* `ve-core` / `ve-render`: `v260_playout_lto_bench_certified` / `v260_render` モジュール — `LivePlayoutConfig` / `PlayoutFailoverMode`（EmergencySlate / HoldLastGoodFrame / BackupPlaylistLoop）/ `Scte35SpliceEvent` / `PlayoutScheduleReport`（`Scene::live_playout` / `EditCommand::SetLivePlayout`）、ANSI/SCTE-35 `splice_insert` バイナリセクション＋MPEG-2 CRC-32 生成 `encode_scte35_splice_insert_packet` / `crc32_mpeg2` / `evaluate_playout_automation_schedule`、**第 24 本目の組み込み WGSL Compute シェーダー `PLAYOUT_SCTE35_V260_WGSL`**（全 24 本 Naga 静的検証済）、および緊急スレート＆ON-AIR HUD パス `apply_playout_scte35_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「📡 24/7 無停止オートメーション・プレイアウト (#121)」タブ、MCP `configure_live_playout_scte35` ツールを追加

### #122 LTO / LTFS テープ＆コールドストレージ向け TAR/Index マニフェスト＆自己修復パリティ管理
* `ve-core` / `ve-render`: `LtoLtfsVaultConfig` / `LtoGeneration`（LTO-8 12TB / LTO-9 18TB / LTO-10 36TB）/ `LtfsTapeFileEntry` / `LtfsVaultArchiveReport`（`Scene::lto_ltfs_vault` / `EditCommand::SetLtoLtfsVault`）、512B POSIX USTAR TAR ヘッダ生成 `build_ustar_header_block`・LTFS Index v2.5 XML 生成 `export_ltfs_index_xml`・往復検証 `verify_ltfs_vault_archive_roundtrip`、および検証 HUD パス `apply_ltfs_vault_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「📼 LTO / LTFS コールドアーカイブ Vault 2.0 (#122)」タブ、MCP `archive_lto_ltfs_vault_manifest` ツールを追加

### #123 GPU/CPU 全 24 WGSL パイプライン統合マイクロベンチマーク＆回帰トレースプロファイラ
* `ve-core` / `ve-render`: `WgslBenchmarkSuiteConfig` / `BenchmarkResolutionTier`（1080p / 4K / 8K）/ `WgslShaderMicroBenchEntry` / `WgslBenchmarkSuiteReport`（`Scene::wgsl_bench_suite` / `EditCommand::SetWgslBenchSuite`）、全 24 WGSL 帯域＆フレーム予算評価 `evaluate_wgsl_pipeline_micro_benchmark` およびプロファイラ HUD パス `apply_wgsl_bench_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「⏱ 全 24 WGSL パイプライン統合マイクロベンチマーク (#123)」タブ、MCP `run_wgsl_24_pipeline_microbench` ツールを追加

### #124 Studio OS v26.0 Ultra 完全認定スイート（168 MCP ツール / 26 ドメイン・全 24 WGSL・全 124/124 項目自己認証）
* `ve-core` / `ve-render`: `StudioOsV26CertifiedConfig` / `CertificationChecklistItem` / `StudioOsV26CertificationReport`（`Scene::studio_os_v26_certified` / `EditCommand::SetStudioOsV26Certified`）、最終自己認定証明書発行 `evaluate_studio_os_v26_certification`、およびゴールド認定シール HUD パス `apply_studio_os_v26_certified_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「🏆 Studio OS v26.0 Ultra 完全認定スイート (#124)」タブ、MCP `certify_studio_os_v26_complete` ツール（第 26 ドメイン `v260_playout_lto_bench_certified`・**全 168 MCP ツール / 26 ドメイン**・**124/124 完全達成**）、およびゴールデン視覚回帰テスト `golden_v260_playout_scte35_ltfs_wgsl24_and_studio_os_ultra_certified` を追加

## [25.0.0] - 2026-12-08

**v25.0「Autonomous Finishing, Shot Matching AI & Hardware Control Surface 3.0」（#117〜#120）** を実装し、**ロードマップ累計 120/124 項目完了・全 164 MCP ツール / 25 ドメイン・全 23 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #117 マルチカメラ自動カラーマッチ AI（ColorChecker 24 パッチ 3×3 CCM＋`.cube` 3D LUT＆第 23 WGSL）
* `ve-core` / `ve-render`: `v250_finishing_shutter_surface_localize` / `v250_render` モジュール — `ColorCheckerMatchConfig` / `ColorChartStandard`（X-Rite Classic 24 / SG 24-Core / SpyderCheckr 24）/ `ColorCheckerMatchReport`（`Scene::colorchecker_match` / `EditCommand::SetColorCheckerMatch`）、リッジ回帰最小二乗 3×3 CCM 解決 `solve_colorchecker_3x3_ccm`、Adobe `.cube` 3D LUT 決定論出力 `export_ccm_cube_lut_3d`、**第 23 本目の組み込み WGSL Compute シェーダー `COLORCHECKER_CCM_V250_WGSL`**（全 23 本 Naga 静的検証済）、および CCM 適用＆24 パッチ HUD パス `apply_colorchecker_ccm_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Color Hub 内「🎨 マルチカメラ ColorChecker 24 CCM 自動マッチ (#117)」タブ、MCP `match_multicam_colorchecker_ccm` ツールを追加

### #118 スマートローリングシャッター＆レンズブリージング自動補正（フレーム間ワープ場推定）
* `ve-core` / `ve-render`: `RollingShutterBreathingConfig` / `SensorReadoutDirection`（TopToBottom / BottomToTop / LeftToRight）/ `RollingShutterCorrectionReport`（`Scene::rolling_shutter_fix` / `EditCommand::SetRollingShutterFix`）、スキュー角＆オートクロップズーム算出 `analyze_rolling_shutter_and_breathing`、およびサブピクセル双線形逆ワープ補正パス `apply_rolling_shutter_breathing_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「📷 スマートローリングシャッター＆レンズブリージング補正 (#118)」タブ、MCP `correct_rolling_shutter_and_breathing` ツールを追加

### #119 オープン・コントロールサーフェス 3.0（MIDI 2.0 UMP / Mackie HUI / EuCon 互換モーターフェーダー）
* `ve-core` / `ve-render`: `ControlSurfaceV3Config` / `ControlSurfaceProtocol`（MIDI 2.0 UMP 32-bit / Mackie HUI 14-bit / EuCon）/ `MotorFaderChannel` / `ControlSurfaceSyncReport`（`Scene::control_surface_v3` / `EditCommand::SetControlSurfaceV3`）、64-bit UMP パケット生成 `encode_midi2_ump_fader_packet`、14-bit HUI 生成 `encode_mackie_hui_fader_packet`、8ch ストリーム整合ハッシュ検証 `evaluate_control_surface_automation`、およびフェーダーバンク HUD パス `apply_control_surface_v3_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Audio Hub 内「🎚 コントロールサーフェス 3.0 (#119)」タブ、MCP `sync_control_surface_midi2_hui` ツールを追加

### #120 マルチリージョン自動ローカライズ・パッケージャ（吹替尺合わせ＋字幕＋タイトル一括ビルド）
* `ve-core` / `ve-render`: `MultiRegionLocalizeConfig` / `RegionLocaleTarget` / `RegionPackageEntry` / `MultiRegionPackageReport`（`Scene::multi_region_localize` / `EditCommand::SetMultiRegionLocalize`）、吹替テンポ比率・自然伸縮レンジ検証＆一括納品マニフェスト生成 `plan_multi_region_localization_packages`、および納品バッジ HUD パス `apply_multi_region_localize_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「🌍 マルチリージョン自動ローカライズ・パッケージャ (#120)」タブ、MCP `package_multi_region_localizations` ツール（第 25 ドメイン `v250_finishing_shutter_surface_localize`・**全 164 MCP ツール / 25 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v250_colorchecker_rolling_surface_and_multiregion` を追加

## [24.0.0] - 2026-12-08

**v24.0「Pro Interchange 2.0, Motion Design Physics & Live Multi-View Wall」（#113〜#116）** を実装し、**ロードマップ累計 116/124 項目完了・全 160 MCP ツール / 24 ドメイン・全 22 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #113 Pure-Rust Alembic / FBX ASCII カメラ・メッシュアニメーション往復パーサ＆エクスポータ
* `ve-core` / `ve-render`: `v240_interchange_multiview_typo_ttml` / `v240_render` モジュール — `AlembicFbxConfig` / `Interchange3DFormat`（FBX 7.4 ASCII / Alembic ASCII）/ `InterchangeCameraKey` / `InterchangeMeshNode`（`Scene::alembic_fbx_interchange` / `EditCommand::SetAlembicFbxInterchange`）、往復検証 `export_interchange_3d_ascii` / `parse_interchange_3d_ascii` / `verify_interchange_3d_roundtrip`、および 3D ワイヤーフレーム＆カメラ軌道投影 `apply_alembic_fbx_wireframe_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「📦 Pure-Rust Alembic / FBX ASCII 3D 相互運用 (#113)」タブ、MCP `roundtrip_alembic_fbx_ascii_scene` ツールを追加

### #114 リアルタイムマルチビュー監視ウォール（4/9/16 分割＋赤/緑タリー＋音声 VU＋UMD ラベル＆第 22 WGSL）
* `ve-core` / `ve-render`: `MultiviewWallConfig` / `MultiviewGridLayout`（2×2 / 3×3 / 4×4）/ `MultiviewTileTally`（`Scene::multiview_wall` / `EditCommand::SetMultiviewWall`）、レイアウト解析 `evaluate_multiview_wall_layout`、**第 22 本目の組み込み WGSL Compute シェーダー `MULTIVIEW_WALL_V240_WGSL`**（全 22 本 Naga 静的検証済）、およびマルチビュー描画パス `apply_multiview_wall_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「📺 リアルタイムマルチビュー監視ウォール (#114)」タブ、MCP `configure_multiview_monitoring_wall` ツールを追加

### #115 プロシージャル 2D/3D タイポグラフィ物理（文字単位重力・ばね・流体溶解・モーフィング）
* `ve-core` / `ve-render`: `TypographyPhysicsConfig` / `TypographyPhysicsMode`（GravityBounce / SpringChainWave / FluidDissolve / HelixMorph3D）/ `GlyphPhysicsState`（`Scene::typography_physics` / `EditCommand::SetTypographyPhysics`）、文字単位決定論シミュレーション `simulate_typography_physics_glyphs` および描画パス `apply_typography_physics_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🔤 プロシージャル 2D/3D タイポグラフィ物理 (#115)」タブ、MCP `simulate_typography_physics_motion` ツールを追加

### #116 放送規格サブタイトル EBU-TT-D / TTML / IMSC 1.1 完全準拠入出力＆ルビ/縦書き変換
* `ve-core` / `ve-render`: `BroadcastSubtitleConfig` / `BroadcastSubtitleStandard`（EBU-TT-D / IMSC 1.1 Text / TTML2）/ `BroadcastSubtitleCue`（`Scene::broadcast_subtitles` / `EditCommand::SetBroadcastSubtitles`）、ルビ `tts:ruby`・縦書き `tbrl` 対応 XML 往復検証 `export_broadcast_ttml_xml` / `parse_broadcast_ttml_xml` / `verify_broadcast_subtitle_roundtrip`、およびセーフエリア HUD `apply_broadcast_subtitle_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「💬 放送規格サブタイトル EBU-TT-D / TTML / IMSC 1.1 (#116)」タブ、MCP `roundtrip_broadcast_ebuttd_imsc_subtitles` ツール（第 24 ドメイン `v240_interchange_multiview_typo_ttml`・**全 160 MCP ツール / 24 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v240_alembic_multiview_typo_physics_and_broadcast_ttml` を追加

## [23.0.0] - 2026-12-08

ロードマップを **v23.0〜v26.0（#109〜#124）** へ拡張し、**v23.0「Immersive Spatial MV-HEVC, ACES 2.0/OCIO v2, 4-Stem Music Mixer & Film Print Lab」（#109〜#112）** を実装しました（**ロードマップ累計 112/124 項目完了・全 156 MCP ツール / 23 ドメイン・全 21 本組み込み WGSL シェーダー**・Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #109 Apple Vision Pro / Spatial Video（MV-HEVC / Stereo 視差＆コンフォート最適化）
* `ve-core` / `ve-render`: `v230_spatial_aces_stem_film` / `v230_render` モジュール — `SpatialStereoMvHevcConfig` / `StereoProjectionLayout`（SideBySide / OverUnder / AnaglyphRedCyan / MvHevcSpatial）/ `SpatialComfortZoneReport`（`Scene::spatial_video_stereo` / `EditCommand::SetSpatialVideoStereo`）、Vergence-Accommodation コンフォートゾーン（≤ 1.5°）自動解析＆安全 IPD/視差クランプ `analyze_spatial_video_comfort_zone`、MV-HEVC (`vexu`/`hfov`/`stri`) メタデータ生成 `build_mv_hevc_spatial_metadata_json`、**第 21 本目の組み込み WGSL Compute シェーダー `SPATIAL_STEREO_V230_WGSL`**（全 21 本 Naga 静的検証済）、およびステレオ合成＆視差 HUD パス `apply_spatial_video_stereo_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🥽 Spatial Video / MV-HEVC ステレオ視差＆コンフォート最適化 (#109)」タブ、MCP `configure_spatial_video_mv_hevc` ツールを追加

### #110 OpenColorIO v2（`.ocio`）＆ ACES 2.0 Output Transform（JMh 知覚色域圧縮 / DRT）
* `ve-core` / `ve-render`: `Aces20ColorConfig` / `Aces20OutputDevice`（SDR Rec.709 100nit / HDR PQ 1000・4000nit / DCI-P3 48nit / Rec.2020 HLG 1000nit）/ `OcioV2ProfileReport`（`Scene::aces20_ocio` / `EditCommand::SetAces20Ocio`）、Pure-Rust `.ocio` v2.3 往復生成・解析 `export_ocio_v2_config` / `parse_ocio_v2_config` / `verify_ocio_v2_roundtrip`、JMh 知覚色域圧縮＋ハイライトロールオフ評価 `evaluate_aces20_drt_pixel`、および `apply_aces20_ocio_drt_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Color Hub 内「🎨 OpenColorIO v2 (.ocio) ＆ ACES 2.0 Output Transform (#110)」タブ、MCP `configure_aces20_ocio_v2_transform` ツールを追加

### #111 オフライン 4-Stem 音楽分離ミキサー（Vocals / Drums / Bass / Other）＆ ビート同期リミックス
* `ve-core` / `ve-render`: `MusicStemMixerConfig` / `StemRemixPreset`（5 プリセット）/ `StemSeparationReport`（`Scene::music_stem_mixer` / `EditCommand::SetMusicStemMixer`）、Pure-Rust 帯域＋Mid/Side＋HPSS トランジェント分離＆ピーク保護リミッター付き再合成 `separate_and_remix_4_stems`、および 4-Stem レベルメーター HUD `apply_music_stem_mixer_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Audio Hub 内「🎚 オフライン 4-Stem 音楽分離ミキサー (#111)」タブ、MCP `remix_4_stem_music_offline` ツールを追加

### #112 プロ映画ラボ：アナログ 16mm/35mm/65mm フィルムグレイン・ハレーション・ゲートウィーブ物理シミュレータ
* `ve-core` / `ve-render`: `FilmPrintLabConfig` / `FilmStockEmulation`（Kodak 5219 500T / Kodak 5207 250D / Fuji Eterna 500 / Ilford HP5+ 16mm モノクロ / IMAX 65mm 250D）/ `FilmLabMetricsReport`（`Scene::film_print_lab` / `EditCommand::SetFilmPrintLab`）、ゲートウィーブ変位算出 `compute_film_gate_weave_offset`、フレーム物理メトリクス `compute_film_lab_frame_metrics`、および 3 層乳剤グレイン・赤層ハレーション・光学ビネットパス `apply_film_print_lab_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Color Hub 内「🎞 プロ映画ラボ (#112)」タブ、MCP `configure_film_print_lab_physics` ツール（第 23 ドメイン `v230_spatial_aces_stem_film`・**全 156 MCP ツール / 23 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v230_spatial_aces20_stem_mixer_and_film_print_lab` を追加

## [22.0.0] - 2026-12-08

**v22.0「Autonomous Story Engine, OpenUSD Native & Studio OS Complete」（#105〜#108）** を実装し、**ロードマップ全 108/108 項目（100%）完全達成・全 152 MCP ツール / 22 ドメイン・全 20 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #105 Pure-Rust OpenUSD（`.usda`）ネイティブシーングラフ相互運用 ＆ カメラ/ライト/アニメーション往復
* `ve-core` / `ve-render`: `v220_usd_bible_os` / `v220_render` モジュール — `OpenUsdStageConfig` / `UsdPrimSpec` / `UsdPrimKind`（`Xform` / `Camera` / `Mesh` / `DomeLight`）/ `UsdTimeSample`（`Scene::openusd_stage` / `EditCommand::SetOpenUsdStage`）、外部 C++ SDK ゼロの `.usda` シリアライザ・パーサー＆往復一致検証 `export_openusd_usda` / `parse_openusd_usda` / `verify_openusd_usda_roundtrip`、および 3D ワイヤーフレーム＆TimeSamples 投影パス `apply_openusd_stage_wireframe_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🌐 Pure-Rust OpenUSD（`.usda`）ネイティブシーングラフ (#105)」タブ、MCP `roundtrip_openusd_usda_stage` ツールを追加

### #106 マルチエピソード番組バイブル ＆ キャラクター/アセット一貫性自動検証 AI プロデューサー
* `ve-core` / `ve-render`: `SeriesBibleConfig` / `BibleCharacterRule` / `SeriesBibleAuditReport`（`Scene::series_bible` / `EditCommand::SetSeriesBible`）、全シーン音量・解像度・字幕長/フォント・キャラ配色・アセット参照整合性を自動監査する `audit_project_against_series_bible`、1-Undo 自動修正コマンド生成 `build_series_bible_autofix_command`、およびキャラカラーパレット＆一貫性 HUD `apply_series_bible_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: AI & Collab Hub 内「📘 マルチエピソード番組バイブル AI プロデューサー (#106)」タブ、MCP `audit_series_bible_consistency` ツールを追加

### #107 決定論バイナリ差分パッチ配信（`.vepatch`）＆ 大規模チーム向けブランチ/マージ競合ビジュアル解決
* `ve-core` / `ve-render`: `VepatchCollabConfig` / `ConflictResolutionStrategy` / `VepatchHeaderReport` / `ThreeWayMergeVisualReport`（`Scene::vepatch_collab` / `EditCommand::SetVepatchCollab`）、Magic `VEPATCH1`＋Base/Target SHA-256 厳格検証付き最小バイナリ差分パッチ生成・適用 `build_vepatch_binary` / `apply_vepatch_binary`、3-Way タイムライン競合解決 `resolve_three_way_timeline_conflicts`、およびブランチ差分 HUD `apply_vepatch_merge_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: AI & Collab Hub 内「🔀 決定論バイナリ差分パッチ（`.vepatch`）＆ 3-Way 競合解決 (#107)」タブ、MCP `build_apply_vepatch_and_merge_conflicts` ツールを追加

### #108 Studio OS 統合診断コンソール・152 MCP ツール自己テスト ＆ 20 本内蔵 WGSL シェーダ完全統合スイート
* `ve-core` / `ve-render`: `StudioOsDiagnosticConfig` / `StudioOsHealthReport`（`Scene::studio_os_diagnostic` / `EditCommand::SetStudioOsDiagnostic`）、統合ヘルス証明書算出 `evaluate_studio_os_health`、**第 20 本目の組み込み WGSL Compute シェーダー `STUDIO_OS_DIAGNOSTIC_V220_WGSL`**（全 20 本 Naga 静的検証済）、および SMPTE 参照バー付きヘルスコンソール HUD `apply_studio_os_health_console_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「🏥 Studio OS 統合診断コンソール (#108)」タブ、MCP `run_studio_os_full_self_diagnostic` ツール（第 22 ドメイン `v220_usd_bible_os`・**全 152 MCP ツール / 22 ドメイン**・**108/108 完全達成**）、およびゴールデン視覚回帰テスト `golden_v220_openusd_bible_vepatch_and_studio_os_complete` を追加

## [21.0.0] - 2026-12-08

**v21.0「Collaborative Live Production Cloud-Free OS & Hardware Ecosystem 2.0」（#101〜#104）** を実装し、**ロードマップ累計 104/108 項目達成・全 148 MCP ツール / 21 ドメイン・全 19 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #101 分散型 LAN マルチマシン GPU レンダーファブリック（タイル分割・耐障害再割当・SHA-256）
* `ve-core` / `ve-render`: `v210_live_fabric_qc` / `v210_render` モジュール — `LanRenderFabricConfig` / `LanFabricNode` / `LanRenderFabricPlan`（`Scene::lan_render_fabric` / `EditCommand::SetLanRenderFabric`）、ハートビート＆GPU スコア重み付き 4K/8K タイル分割＆離脱ノード自動再割当 `schedule_lan_render_tiles`、独立再計算 SHA-256 結合検証 `verify_tile_reassembly_sha256`、およびタイル境界＆フェイルオーバー HUD `apply_lan_fabric_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「🌐 分散型 LAN マルチマシン GPU レンダーファブリック (#101)」タブ、MCP `plan_lan_gpu_render_fabric` ツールを追加

### #102 リアルタイム AR ライブスタジオ（クロマキー不要セグメンテーション＋3D 仮想セット合成）
* `ve-core` / `ve-render`: `ArLiveStudioConfig` / `VirtualSetTheme`（4 テーマ・`Scene::ar_live_studio` / `EditCommand::SetArLiveStudio`）、クロマキー不要前景マット推定 `estimate_keyless_foreground_matte`、**第 19 本目の組み込み WGSL Compute シェーダー `AR_LIVE_STUDIO_V210_WGSL`**（全 19 本 Naga 静的検証済）、およびスピル抑制・仮想カメラ連動 3D セット・仮想モニター合成パス `apply_ar_live_studio_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🎬 リアルタイム AR ライブスタジオ (#102)」タブ、MCP `configure_ar_live_studio_keyless` ツールを追加

### #103 双方向 OSC / MIDI / DMX512 舞台照明 ＆ タイムコード（LTC / MTC）同期コントローラー
* `ve-core` / `ve-render`: `StageLightingSyncConfig` / `DmxFixtureSpec` / `DmxArtNetFrame` / `LtcAudioReport`（`Scene::stage_lighting_sync` / `EditCommand::SetStageLightingSync`）、ビート＆映像色連動 Art-Net 4 OpDmx（530B）・OSC・MIDI CC 生成 `generate_dmx_artnet_and_osc_frame`、SMPTE 12M 80-bit バイフェーズマーク 48kHz LTC 音声波形合成 `synthesize_smpte_ltc_pcm`、および DMX チャンネル＆LTC 波形 HUD `apply_stage_dmx_ltc_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Audio Hub 内「🎛 双方向 OSC / MIDI / DMX512 ＆ SMPTE LTC 同期 (#103)」タブ、MCP `generate_dmx512_osc_midi_ltc_sync` ツールを追加

### #104 プロフェッショナル QC スコープ群（CIE 1931 色度図・3D LUT キューブ・オーディオ位相相関・4x True Peak）
* `ve-core` / `ve-render`: `ProQcScopeConfig` / `GamutStandard`（Rec.709 / DCI-P3 / Rec.2020・`Scene::pro_qc_scopes` / `EditCommand::SetProQcScopes`）、CIE 1931 xy 変換＆ガモット判定 `linear_srgb_to_cie1931_xy` / `is_cie_xy_in_gamut`、4x Catmull-Rom オーバーサンプリング True Peak (dBTP) ＆ L/R 位相相関測定 `measure_4x_true_peak_and_phase`、一括 QC 診断 `analyze_pro_qc_scopes`、および統合スコープ HUD `apply_pro_qc_scopes_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Color Hub 内「🔬 プロフェッショナル QC スコープ群 (#104)」タブ、MCP `analyze_pro_qc_scopes_cie_true_peak` ツール（第 21 ドメイン `v210_live_fabric_qc`・**全 148 MCP ツール / 21 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v210_lan_fabric_ar_live_dmx_and_pro_qc_scopes` を追加

## [20.0.0] - 2026-12-08

**v20.0「Neural Relighting, 4DGS Volumetric Editing & Spatial Audio 2.0」（#97〜#100）** を実装し、**ロードマップ累計 100/108 項目達成・全 144 MCP ツール / 20 ドメイン・全 18 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #97 固有画像分解（Albedo / Shading / Specular）＆ 決定論 AI ポートレート再ライティング
* `ve-core` / `ve-render`: `v200_neural_relight_4dgs` / `v200_render` モジュール — 色度保存 5×5 固有画像分解 `decompose_intrinsic_luma_buffers`・色温度変換 `kelvin_to_linear_rgb`・4 種照明リグプリセット `lamps_for_relight_preset`（`Scene::neural_relight` / `EditCommand::SetNeuralRelight`）、**第 18 本目の組み込み WGSL シェーダー `INTRINSIC_RELIGHT_V200_WGSL`**（全 18 本 Naga 静的検証済）、および 3 分割固有層プレビュー対応再ライティングパス `apply_neural_relight_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「💡 固有画像分解＆AI ポートレート再ライティング (#97)」タブ、MCP `apply_intrinsic_neural_relighting` ツールを追加

### #98 3D Gaussian Splatting インタラクティブ彫刻・SH 色補正・時間変化 4DGS 再生エンジン
* `ve-core` / `ve-render`: `Volumetric4DgsConfig` / `SplatSculptStroke`（5 種非破壊ブラシ: 膨張/摘み/平滑/着色/球体クロップ）/ `FourDgsDeformMode`（4 種時間変形モード・`Scene::volumetric_4dgs` / `EditCommand::SetVolumetric4Dgs`）、決定論 Z ソート評価 `evaluate_4dgs_splats_at_time`、および 4DGS ボリューメトリック描画パス `apply_volumetric_4dgs_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🧊 3DGS/4DGS ボリューメトリック彫刻＆4D 再生 (#98)」タブ、MCP `sculpt_and_render_4dgs_volume` ツールを追加

### #99 物理音響レイトレーシング室内残響（3D 鏡像 IR 生成 ＆ 動的ドップラー効果）
* `ve-core` / `ve-render`: `AcousticRayRoomConfig` / `RoomMaterialPreset`（4 種壁面吸音マテリアル・`Scene::acoustic_ray_room` / `EditCommand::SetAcousticRayRoom`）、音速 343 m/s 物理ドップラー算出 `compute_doppler_pitch_ratio`、Allen-Berkley 3D 鏡像法による両耳 ITD/ILD ステレオ IR＆Sabine RT60 合成 `synthesize_room_raytraced_stereo_ir`、疎タップ IR 畳み込み `convolve_mono_with_stereo_ir_doppler`、および部屋マップ＆反射光線 HUD `apply_acoustic_ray_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Audio Hub 内「🏛 物理音響レイトレーシング室内残響＆ドップラー (#99)」タブ、MCP `simulate_raytraced_room_acoustics_doppler` ツールを追加

### #100 マルチシーン・マルチ解像度 一括 QA オートパイロット（PSE 光過敏/黒味/音割れ/リップシンク自動修正）
* `ve-core` / `ve-render`: `QaAutopilotConfig` / `QaAutopilotReport`（`Scene::qa_autopilot` / `EditCommand::SetQaAutopilot`）、ITU-R BT.1702 光過敏フラッシュ・連続黒フレーム・True Peak クリッピング・EBU R37 リップシンクずれ・低コントラスト字幕の一括監査 `run_multiscene_qa_autopilot`、1-Undo 修正マーカー＆ラウドネス保護コマンド生成 `build_qa_autopilot_autofix_command`、および QA スコアゲージ HUD `apply_qa_autopilot_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「🩺 マルチシーン一括 QA オートパイロット (#100)」タブ、MCP `run_multiscene_qa_autopilot_and_fix` ツール（第 20 ドメイン `v200_neural_relight_4dgs`・**全 144 MCP ツール / 20 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v200_relight_4dgs_acoustic_and_qa_autopilot` を追加

## [19.0.0] - 2026-12-07

新ロードマップ v19.0〜v22.0（#93〜#108）第 1 弾 **v19.0「Neural Optical Flow, Virtual Production & Generative Cinema Foundry」（#93〜#96）** を実装し、**ロードマップ累計 96/108 項目実装済・全 140 MCP ツール / 19 ドメイン・全 17 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #93 マルチスケール Optical Flow 2.0 ＆ 120/240fps フレーム補間・モーションブラー再合成
* `ve-core` / `ve-render`: `v190_neural_icvfx` / `v190_render` モジュール — マルチスケールピラミッド双方向 Horn-Schunck 密オプティカルフロー＆オクルージョン検出 `estimate_bidirectional_optical_flow`、任意時刻中間フレーム補間 `synthesize_interpolated_frame_rgba`、リタイム診断 `analyze_optical_flow_retime`（`Scene::optical_flow_v2` / `EditCommand::SetOpticalFlowV2`）、**第 17 本目の組み込み WGSL シェーダー `OPTICAL_FLOW_WARP_V190_WGSL`**（全 17 本 Naga 静的検証済）、および方向性モーションブラー＆動きベクトル HUD パス `apply_optical_flow_v2_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🌊 Optical Flow 2.0 ＆ 120/240fps フレーム補間・モーションブラー再合成 (#93)」タブ、MCP `analyze_optical_flow_v2_and_retime` ツールを追加

### #94 バーチャルプロダクション ICVFX（LED ウォール視差錐台・モアレ低減・Genlock 診断）
* `ve-core` / `ve-render`: `VirtualProdIcvfxConfig` / `LedWallGeometry`（`CurvedArc` / `FlatStudio` / `Wrap270Dome` / `CeilingAndWall`・`Scene::virtual_prod_icvfx` / `EditCommand::SetVirtualProdIcvfx`）、6DoF カメラ視差錐台 UV 投影＆ナイキストモアレ危険度・Genlock 位相診断 `compute_icvfx_frustum_projection`、およびインナー錐台モアレ低減ローパス＆アウター環境光ウォールパス `apply_icvfx_led_wall_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🎥 バーチャルプロダクション ICVFX（LED ウォール視差錐台・モアレ低減）(#94)」タブ、MCP `configure_virtual_production_icvfx` ツールを追加

### #95 決定論プロシージャル Foley ＆ 映像イベント同期効果音ジェネレータ（48kHz）
* `ve-core` / `ve-render`: `ProceduralFoleyConfig` / `FoleyEventKind`（足音・ウッシュ・シネマティックインパクト・雨環境音・クリック・ライザー・`Scene::procedural_foley` / `EditCommand::SetProceduralFoley`）、決定論キュー配置 `plan_foley_cues_for_duration`、Pure-Rust 物理モデリング 48kHz ステレオ PCM＋Schroeder リバーブ合成 `synthesize_procedural_foley_stereo_pcm`、1-Undo マーカー配置 `build_foley_markers_command`、および映像同期ストリップ HUD `apply_procedural_foley_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Audio Hub 内「🔊 決定論プロシージャル Foley ＆ 映像同期効果音ジェネレータ (#95)」タブ、MCP `synthesize_procedural_foley_score` ツールを追加

### #96 ゼロ知識 C2PA 風来歴証明（マークル木コミットメント＆選択的開示検証）
* `ve-core` / `ve-render`: `ZkProvenanceConfig` / `ProvenanceClaimKind` / `ProvenanceEditStep`（`Scene::zk_provenance` / `EditCommand::SetZkProvenance`）、ソルト付き SHA-256 コミットメント `commit_provenance_step`、マークル木包含証明生成＆検証 `build_zk_provenance_merkle_proof` / `verify_zk_provenance_proof`、秘匿パラメータ非露出の C2PA 互換 JSON マニフェスト生成 `export_c2pa_compatible_manifest_json`、および検証済みクレストバッジ HUD `apply_zk_provenance_badge_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「🔐 ゼロ知識 C2PA 風来歴証明（マークル木コミットメント＆選択的開示検証）(#96)」タブ、MCP `build_and_verify_zk_provenance` ツール（第 19 ドメイン `v190_neural_icvfx`・**全 140 MCP ツール / 19 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v190_optical_flow_icvfx_foley_and_zk_provenance` を追加

## [18.0.0] - 2026-12-07

Next-Gen Autonomous Cinema & Post-Quantum Long-Term Archive 最終マイルストーン **v18.0（#89〜#92）** を実装し、**ロードマップ全 92/92 項目（100%）完全達成・全 136 MCP ツール / 18 ドメイン・全 16 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #89 自律マルチカム監督 AI ＆ 感情曲線ペーシング最適化
* `ve-core` / `ve-render`: `v180_cinema_archive` / `v180_render` モジュール — 4 種演出アーク（`DramaticBuild` / `DocumentaryCalm` / `HighEnergyShorts` / `PodcastConversation`）の感情曲線（Valence / Arousal / Pacing BPM）＆自動マルチカム切替／ピーク B-Roll キューシート生成 `synthesize_emotion_curve_and_cues`・1-Undo マーカー一括配置 `build_autonomous_director_markers_command`（`Scene::autonomous_director` / `EditCommand::SetAutonomousDirector`）、および感情曲線スパークライン HUD `apply_autonomous_director_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: AI & Collab Hub 内「🎬 自律マルチカム監督 AI ＆ 感情曲線ペーシング最適化 (#89)」タブ、MCP `direct_autonomous_multicam_pacing` ツールを追加

### #90 プロシージャル 3D 世界・気象・群衆ジェネレータ
* `ve-core` / `ve-render`: 日英プロンプト解析 `parse_world_prompt_to_config`、4 種バイオーム（`AlpineMountains` / `CyberpunkMetropolis` / `DesertCanyon` / `OceanArchipelago`）＆ 4 種気象（`ClearSun` / `HeavyRain` / `BlizzardSnow` / `Thunderstorm`）、fBm フラクタル地形 `sample_procedural_fbm_height`、Craig Reynolds Boids 3 ルール群衆シミュレーション `simulate_crowd_boids_at_time`（`Scene::procedural_world` / `EditCommand::SetProceduralWorld`）、および透過背景プロシージャル合成パス `apply_procedural_world_background_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🌍 プロシージャル 3D 世界・気象・群衆ジェネレータ (#90)」タブ、MCP `generate_procedural_3d_world_weather_crowd` ツールを追加

### #91 SMPTE DCP ＆ IMF 劇場・配信マスタリングパッケージャー
* `ve-core` / `ve-render`: `CinemaMasteringPackageConfig`（`SmpteDcp2k` / `SmpteDcp4k` / `SmpteImfApp2E`・`Scene::cinema_mastering` / `EditCommand::SetCinemaMastering`）、CIE 1931 XYZ D65 12-bit (2.6γ / DCI 48:52.37) 往復変換 `linear_srgb_to_xyz_d65_12bit` / `xyz_d65_12bit_to_linear_srgb`、SMPTE CPL/PKL/ASSETMAP XML 生成 `generate_smpte_cpl_xml` / `generate_smpte_pkl_xml` / `generate_smpte_assetmap_xml`、Dolby Atmos ADM 連携準拠監査 `audit_dcp_imf_compliance`、第 16 本目の組み込み WGSL シェーダー `DCP_XYZ_D65_12BIT_V180_WGSL`（全 16 本 Naga 静的検証済）、および DCI Scope ガイド＆XYZ12 プレビュー `apply_dcp_imf_mastering_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「🎞 SMPTE DCP ＆ IMF 劇場・配信マスタリングパッケージャー (#91)」タブ、MCP `package_smpte_dcp_imf_master` ツールを追加

### #92 耐量子署名 ＆ 自己修復パリティ付き長期保存アーカイブ
* `ve-core` / `ve-render`: `PqArchiveConfig`（`Scene::pq_archive` / `EditCommand::SetPqArchive`）、Pure-Rust ゼロ依存ポスト量子 Winternitz OTS+ (w=16, SHA-256 ハッシュチェーン＋チェックサム) 署名＆検証 `pq_wots_keygen_and_sign` / `pq_wots_verify`、Systematic Cauchy GF(2^8)（原始多項式 `0x11D`）Reed-Solomon 互換自己修復パリティ符号化＆任意シャード消失ガウス消去復元 `encode_gf256_rs_parity_archive` / `recover_gf256_rs_parity_archive`、50 年再現環境マニフェスト `build_50_year_repro_manifest_json`、および検証済みアーカイブシール HUD `apply_pq_archive_seal_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「🛡 耐量子署名（WOTS+）＆ 自己修復パリティ（GF(2^8) RS）50 年アーカイブ (#92)」タブ、MCP `seal_and_recover_pq_parity_archive` ツール（第 18 ドメイン `v180_cinema_archive`・**全 136 MCP ツール / 18 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v180_director_world_dcp_and_pq_archive` を追加

## [17.0.0] - 2026-12-07

Pro Broadcast, Live Motion & Cloud-Free Mesh マイルストーン **v17.0（#85〜#88）** を実装し、**ロードマップ累計 88/92 項目達成・全 132 MCP ツール / 17 ドメイン・全 15 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #85 NDI / SMPTE ST 2110 互換 LAN 低遅延ビデオ＆オーディオバス
* `ve-core` / `ve-render`: `v170_broadcast_mesh` / `v170_render` モジュール — `BroadcastBusConfig` / `BroadcastPtpClock`（IEEE 1588-2008 PTP＆90kHz RTP タイムスタンプ・`Scene::broadcast_bus` / `EditCommand::SetBroadcastBus`）、IEEE CRC-32 検証付きバイナリパケット `encode_broadcast_frame_packet` / `decode_broadcast_frame_packet`・実 UDP ループバック検証 `verify_broadcast_udp_loopback`・RFC 4566 SMPTE ST 2110-20/30 SDP マニフェスト生成 `generate_st2110_sdp_manifest`、第 15 本目の組み込み WGSL シェーダー `BROADCAST_YUV_PACK_V170_WGSL`（全 15 本 Naga 静的検証済）、CPU 決定論 UYVY422 パック往復 `pack_linear_frame_to_st2110_uyvy422` / `unpack_st2110_uyvy422_to_linear`、および放送セーフエリア／タリー／PTP HUD パス `apply_broadcast_bus_monitor_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「📡 NDI / SMPTE ST 2110 互換 LAN 低遅延ビデオ＆オーディオバス (#85)」タブ、MCP `configure_broadcast_lan_bus` ツールを追加

### #86 ライブ字幕リアルタイム翻訳 ＆ 多言語同時焼込配信
* `ve-core` / `ve-render`: `LiveMultilingualCaptionConfig` / `LiveSubtitleStreamTarget` / `GlossaryTerm`（`Scene::live_multilingual_captions` / `EditCommand::SetLiveMultilingualCaptions`）、オフライン用語集＋放送辞書翻訳 `translate_live_caption_offline`・逐次取込 `ingest_live_audio_chunk_caption`・配信先別 WebVTT 出力 `export_live_stream_webvtt`、および単一／全言語同時焼込オーバーレイ `apply_live_multilingual_caption_burnin_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Deliver Hub 内「🌐 ライブ字幕リアルタイム翻訳＆多言語同時焼込配信 (#86)」タブ、MCP `stream_live_multilingual_captions` ツールを追加

### #87 P2P E2EE アセット同期 ＆ ライブカーソル音声通話（クラウドレス協働）
* `ve-core` / `ve-render`: `P2pMeshCollabConfig` / `MeshPeerPresence` / `AssetChunkManifestEntry`（`Scene::p2p_mesh_collab` / `EditCommand::SetP2pMeshCollab`）、Pure-Rust ゼロ依存 Encrypt-then-MAC E2EE（RFC 8439 ChaCha20＋RFC 2104 HMAC-SHA256 認証タグ定数時間検証）`derive_mesh_session_key` / `encrypt_e2ee_chunk` / `decrypt_e2ee_chunk`、SHA-256 コンテンツアドレス差分チャンク同期 `split_asset_to_sync_chunks` / `diff_missing_asset_chunks`、ITU-T G.711 μ-law LAN 音声フレーム＆VAD `encode_lan_voice_frame_mulaw` / `decode_lan_voice_frame_mulaw` / `evaluate_voice_vad_db`、およびピアライブカーソル＆通話発話リング描画 `apply_p2p_mesh_peer_cursor_overlay_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: AI & Collab Hub 内「🔐 P2P E2EE アセット差分同期＆ライブカーソル音声通話 (#87)」タブ、MCP `sync_p2p_e2ee_mesh_and_voice` ツールを追加

### #88 Euphonix / Tangent 互換ハードウェアカラーパネルマッピング
* `ve-core` / `ve-render`: `ColorPanelMappingConfig` / `ColorPanelProtocol`（Tangent Hub / Euphonix EuCon / MIDI Trackball）/ `ColorPanelPage` / `ColorPanelSurfaceEvent`（`Scene::color_panel_mapping` / `EditCommand::SetColorPanelMapping`）、3-Way トラックボール＆リング＆ダイヤルの 1-Undo `SceneColorGrade` 変換 `apply_color_panel_event_to_grade` / `build_color_panel_grade_command`、Tangent Hub XML エクスポート `encode_tangent_hub_xml_map`、CRC-32 付き EuCon OLED/LED 返送パケット `encode_eucon_led_feedback_packet` / `decode_eucon_led_feedback_packet`、およびプレビュー 3-Way 偏向ゲージ HUD `apply_color_panel_surface_hud_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Color Hub 内「🎛 Euphonix / Tangent 互換ハードウェアカラーパネルマッピング (#88)」タブ、MCP `map_hardware_color_panel_surface` ツール（第 17 ドメイン `v170_broadcast_mesh`・**全 132 MCP ツール / 17 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v170_broadcast_live_caption_mesh_and_color_panel` を追加

## [16.0.0] - 2026-12-07

Cinema VFX Studio Pro マイルストーン **v16.0（#81〜#84）** を実装し、**ロードマップ累計 84/92 項目達成・全 128 MCP ツール / 16 ドメイン・全 14 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #81 ローカル AI インペインティング（動画オブジェクト除去）＆ ロトマット 2.0
* `ve-core` / `ve-render`: `v160_cinema_vfx` / `v160_render` モジュール — 複数ソフト楕円マスク領域 `InpaintRegion2D` と 3 種手法（`SpatioTemporalPatchMatch` / `EdgeGuidedDiffusion` / `BackgroundCleanPlate`）による周囲 8 方向非マスクパッチ補完、およびトリマップ＋色距離＋髪の毛高周波エッジ最適化＆スピル抑制 `RotoMatte2Config` / `apply_inpaint_and_roto_matte_2_pass`（`Scene::vfx_inpaint_roto2` / `EditCommand::SetInpaintRoto2`）を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🪄 ローカル AI インペインティング＆ロトマット 2.0 (#81)」タブ、MCP `apply_ai_inpaint_and_roto_matte_2` ツールを追加

### #82 マルチレイヤー Deep Compositing（深度サンプル合成）
* `ve-core` / `ve-render`: `DeepSample` / `DeepImage` / `DeepCompositingConfig`（`Scene::deep_compositing` / `EditCommand::SetDeepCompositing`）、OpenEXR Deep 準拠の Beer-Lambert 体積重なり厳密分割 `split_overlapping_deep_sample`・`merge_deep_images`・`flatten_deep_pixel`、Pure-Rust コンパクトバイナリ `.vedeep` 入出力 `encode_deep_image_bytes` / `decode_deep_image_bytes`、および Deep ボリューメトリック霧合成＆深度サンプル数ヒートマップ `apply_deep_compositing_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🧊 マルチレイヤー Deep Compositing (#82)」タブ、MCP `compose_deep_depth_layers` ツールを追加

### #83 6DoF SLAM カメラトラッキング ＆ AR オクルージョン合成
* `ve-core` / `ve-render`: ピンホール内部モデル `SlamCameraModel`・6DoF 軌跡＆疎 3D 点群＆地面平面フィッティング `solve_slam_6dof_trajectory`・`evaluate_slam_pose_at_time`・1-Undo 軌跡ベイク `build_slam_camera_bake_command`（`Scene::slam_ar` / `EditCommand::SetSlam6Dof`）、および実写前景による AR 深度オクルージョン＋地面グリッド＋疎点群オーバーレイ `apply_slam_ar_occlusion_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「📍 6DoF SLAM カメラトラッキング＆AR オクルージョン合成 (#83)」タブ、MCP `solve_6dof_slam_and_ar_occlusion` ツールを追加

### #84 Camera RAW / CinemaDNG / ARRIRAW 互換デベイヤ ＆ ログパイプライン
* `ve-core` / `ve-render`: Bayer 4 配列（RGGB/BGGR/GRBG/GBRG）＆ 4 種カメラプロファイル（`CinemaDng16` / `ArriRawLogC4` / `RedRawIpp2` / `SonyVeniceXocn`）対応 `CameraRawDevelopConfig`（`Scene::camera_raw` / `EditCommand::SetCameraRawDevelop`）、5×5 勾配補正リニアデベイヤ `debayer_bayer_malvar_he_cutler`、Little-Endian TIFF/IFD（Tag 33421/33422 CFA）CinemaDNG 互換入出力 `encode_cinema_dng_raw` / `parse_cinema_dng_raw`、第 14 本目の組み込み WGSL Compute シェーダー `RAW_DEBAYER_V160_WGSL`（全 14 本 Naga 静的検証済）、および非破壊現像パス `develop_raw_bayer_frame_to_linear` / `apply_camera_raw_develop_pass` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: Color Hub 内「📷 Camera RAW / CinemaDNG / ARRIRAW デベイヤ＆ログ現像 (#84)」タブ、MCP `develop_camera_raw_and_debayer` ツール（第 16 ドメイン `v160_cinema_vfx_pro`・**全 128 MCP ツール / 16 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v160_inpaint_deep_slam_and_camera_raw` を追加

## [15.0.0] - 2026-12-07

Hyper-Real GPU Engine, 3D Gaussian Splatting & Spatial Atmos Audio マイルストーン **v15.0（#77〜#80）** を実装し、**ロードマップ累計 80/92 項目達成・全 124 MCP ツール / 15 ドメイン・全 13 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。また `docs/future_features.md` を **v15.0〜v18.0（#77〜#92）** へ拡張しました。

### #77 リアルタイム GPU プレビュー直結 ＆ スワップチェーン最適化
* `ve-core` / `ve-render`: `v150_hyperreal` / `v150_render` モジュール — DirectZeroCopy / TripleBufferedF16 / CpuFallback 切替・Mailbox 低遅延 VSync・HDR10 PQ パススルー対応 `GpuSurfacePresentConfig`（`Project::gpu_surface` / `EditCommand::SetGpuSurfacePresent`）、PCIe/DMA 転送削減率理論算出 `compute_surface_dma_savings`、第 13 本目の組み込み WGSL Compute シェーダー `GPU_SURFACE_PRESENT_V150_WGSL`（Rgba16Float Linear → sRGB/PQ10 ODT＋ペーシングバー・全 13 本 Naga 静的検証済）、決定論 CPU リファレンス `apply_gpu_surface_present_cpu`、および 4K/8K フレームペーシング実測 `benchmark_gpu_surface_present` を実装
* `ve-app` / `ve-mcp`: Deliver Hub 内「⚡ GPU プレビュー直結スワップチェーン最適化 (#77)」タブ、MCP `configure_gpu_surface_present` ツールを追加

### #78 マルチスレッド非同期フィルムストリップサムネイル ＆ ズーム連動マルチ解像度波形ピラミッド
* `ve-core` / `ve-render`: `MediaThumbnailWaveformConfig`（`Project::media_pyramid` / `EditCommand::SetMediaPyramidConfig`）、1× / 4× / 16× / 64× の 4 段階ミップを親集約で構築しズーム倍率に応じて $O(1)$ 選択する `MultiResWaveformPyramid` / `build_multires_waveform_pyramid` / `query_for_zoom`、および `std::thread::scope` 並列ワーカーでタイムラインサムネイル＋SHA-256 コンテンツハッシュ＆平均 RGB を非同期生成する `generate_filmstrip_thumbnails_parallel` を実装
* `ve-app` / `ve-mcp`: Edit Hub 内「🎞 非同期フィルムストリップ＆4 段階マルチ解像度波形ピラミッド (#78)」タブ、MCP `build_multires_waveform_and_filmstrip` ツールを追加

### #79 3D ガウシアンスプラッティング（3DGS `.ply`）＆ 簡易 NeRF ボリューム合成
* `ve-core` / `ve-render`: `ItemKind::GaussianSplat3D` / `GaussianSplat3DConfig`（`EditCommand::SetGaussianSplat3D`）、ASCII ＆ `binary_little_endian` 両対応 3DGS `.ply` パーサ＆ASCII エンコーダ `parse_3dgs_ply` / `encode_3dgs_ply_ascii`、4 種プロシージャルビルトインシーン（`StudioTurntableGem` / `NeonCyberStreet` / `FloatingBotanicals` / `NeuralCloudNerf`）、EWA 楕円体 2D 共分散射影＋深度ソート α 合成＋SH-L1 ビュー依存シェーディングおよび簡易 NeRF 放射輝度場ボリュームレイマーチング `render_gaussian_splat_3d_item` を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🌌 3D ガウシアンスプラッティング＆簡易 NeRF 合成 (#79)」タブ、MCP `compose_gaussian_splat_3d_or_nerf` ツールを追加

### #80 Dolby Atmos 互換 ADM BWF ＆ 3D オブジェクト空間音響ミキサー
* `ve-core` / `ve-audio`: `SpatialAtmosConfig` / `AtmosBedLayout`（7.1.4 / 5.1.2 / 5.1 / BinauralMonitor）・最大 16 移動 3D オーディオオブジェクト軌道評価 `evaluate_atmos_object_position`（`Scene::spatial_atmos` / `EditCommand::SetSpatialAtmos`）、ITU-R BS.2076 準拠 `generate_adm_xml`・RIFF/WAVE `bext`/`axml`/`chna` チャンク付きマルチチャンネル書き出し `encode_adm_bwf_wav` ＆ 検証 `inspect_adm_bwf_wav`、VBAP 空間ベッド＋オブジェクト合成 `render_atmos_multichannel_adm_pcm` / `export_atmos_adm_bwf_file`、およびリアルタイム・バイノーラル HRTF（ITD/ILD）ヘッドホン試聴 `render_atmos_binaural_preview_stereo` を実装
* `ve-app` / `ve-mcp`: Audio Hub 内「🎧 Dolby Atmos 互換 ADM BWF＆3D 空間音響ミキサー (#80)」タブ（トップダウン X-Y 3D オブジェクトレーダー付）、MCP `mix_spatial_atmos_and_export_adm_bwf` ツール（第 15 ドメイン `v150_hyperreal_spatial`・**全 124 MCP ツール / 15 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v150_gpu_surface_filmstrip_3dgs_and_atmos` を追加

## [14.0.0] - 2026-12-06

Open Ecosystem, Autonomous Production Studio & Enterprise Scale マイルストーン **v14.0（#73〜#76）** を実装し、**ロードマップ全 76 項目 100% 達成・全 120 MCP ツール / 14 ドメイン・全 12 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #73 マルチプロジェクト・シリーズ制作管理 ＆ ブランドデザインシステム（共有トークン ＆ 一括切替）
* `ve-core`: `v140_ecosystem` モジュール — 4 種ビルトインブランドプリセット（`CyberTech` / `EditorialCinema` / `PopCreator` / `CorporateClean`）対応 `BrandTokenSet` / `BrandDesignSystem`（SHA-256 指紋付）、非破壊差分プレビュー `preview_brand_system_diff`、1-Undo 一括反映 `build_apply_brand_system_command`、複数 `.veproj` ディレクトリ一括同期 `sync_brand_system_to_workspace_dir`、シリーズエピソード整合性監査 `audit_series_workspace_consistency`（`Project::brand_system` / `EditCommand::SetBrandDesignSystem`）を実装
* `ve-app` / `ve-mcp`: AI & Collab Hub 内「🏷 #73 ブランドデザインシステム＆シリーズ管理」タブ、MCP `manage_brand_design_system` ＆ `manage_series_workspace` ツールを追加

### #74 エージェント・スウォーム編集スタジオ（編集スタイルローカル学習・タイムライン DSL・視覚差分検証ループ・全 120 MCP ツール）
* `ve-core` / `ve-render`: 過去 `.veproj` 群から平均カット尺・標準偏差・ギャップ・テロップ密度・8 ビン色相ヒストグラム・テンポ類型を完全オフライン学習する `EditingStyleProfile` / `learn_editing_style_from_projects`（`Project::style_profile` / `EditCommand::SetEditingStyleProfile`）、構造化タイムラインクエリ DSL `evaluate_timeline_query_dsl`、および 8×8 ブロック RGB 3 チャンネル平均 SSIM・PSNR (dB)・Sobel エッジ変化率による自律視覚差分検証 `evaluate_visual_diff` を実装
* `ve-app` / `ve-mcp`: AI & Collab Hub 内「🧠 #74 スウォーム AI 編集スタイル学習＆DSL/SSIM 視覚検証」タブ、MCP `learn_editing_style_profile` / `query_timeline_dsl` / `run_visual_diff_verify_loop` ツール（第 14 ドメイン `v140_ecosystem_enterprise`・**全 120 MCP ツール / 14 ドメイン**）を追加

### #75 プラグインエコシステム v2（WASM コンポーネント拡張・カスタム UI/ジェネレータ/音声 DSP ＆ パッケージ管理）
* `ve-plugin-api`: `ecosystem_v2` モジュール — 宣言的インスペクタ UI スキーマ `DeclarativeUiSchema` / `DeclarativeUiControl`、サンドボックス WebAssembly 1.0 音声ブロック DSP ABI `WasmAudioDspPlugin`（`process_audio_block`）＆サンプルバイナリ `build_sample_wasm_audio_gain_clip`、映像トランジション ABI `WasmTransitionPlugin`（`process_transition`）＆サンプルバイナリ `build_sample_wasm_transition_crossfade`、ジェネレータ `generate_v2_plugin_lower_third_items`、SemVer 依存グラフ解決 `resolve_package_dependencies`、および SHA-256 署名検証＋ロックファイル出力付き `OfflinePackageManagerV2`（公式 4 パッケージビルトイン）を実装
* `ve-app` / `ve-mcp`: Deliver Hub 内「🧩 #75 プラグインエコシステム v2」タブ（宣言的 UI ライブ自動生成＋サンドボックス検証ボタン付）、MCP `manage_wasm_ecosystem_v2` ツールを追加

### #76 エンタープライズ品質 ＆ 長期運用基盤（全バージョンマイグレーション保証・SSIM/LUFS 回帰 CI・アクセシビリティ WCAG AAA）
* `ve-core` / `ve-render` / `.github/workflows/ci.yml`: `v0.1`〜`v14.0` 全 11 代表バージョン互換検証 `verify_all_schema_migrations`、決定論 SSIM/PSNR・フレーム描画時間・推定メモリ・LUFS・WCAG AAA を一括判定する `run_enterprise_regression_suite` ＆専用 CI ゲート `enterprise_v140_regression_gate`（Ubuntu / Windows 両ジョブへ統合）、WCAG 2.1 AAA コントラスト監査 `audit_scene_wcag_aaa` ＆ 1-Undo 自動修正 `build_wcag_aaa_autofix_commands`、Viénot/Brettel 色覚多様性シミュレーション（P/D/T/A 型）＆コントラスト警告ヒートマップ `apply_cvd_simulation_pass`（第 12 本目 WGSL シェーダー `ACCESSIBILITY_CVD_V140_WGSL`・Naga 検証済）、および WAI-ARIA スクリーンリーダーマニフェスト出力 `export_screen_reader_manifest` を実装
* `ve-app` / `ve-mcp`: Deliver Hub 内「🏛 #76 エンタープライズ品質保証＆WCAG AAA」タブ、MCP `run_enterprise_migration_and_regression_gate` / `configure_accessibility_wcag_aaa` ツール、およびゴールデン視覚回帰テスト `golden_v140_brand_cvd_wcag_and_wasm_v2` を追加

## [13.0.0] - 2026-12-06

Next-Gen 3D Cinema, Volumetric VFX & Procedural Simulation マイルストーン **v13.0（#69〜#72）** を実装し、ロードマップ累計 **72 項目達成・全 112 MCP ツール / 13 ドメイン・全 11 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #69 スケルタル 3D キャラクターアニメーション ＆ glTF / VRM スキニング再生（LBS ＋ モーフターゲット表情制御）
* `ve-core` / `ve-render`: `v130_cinema3d` / `v130_render` モジュール — 標準 12 ボーンヒューマノイド＋6 種 VRM 互換表情モーフターゲット生成器 `build_humanoid_skinned_mesh`、glTF 2.0 / `.glb` / `.vrm` の `skins`・`JOINTS_0`・`WEIGHTS_0`・`targets` パーサ `parse_gltf_or_vrm_skinned`＆GLB エンコーダ `encode_skinned_mesh_to_glb`、階層 FK ＆ 4-Bone Linear Blend Skinning (LBS)＋表情モーフ評価器 `evaluate_skinned_mesh_lbs`、#59 BVH ＆ #54 VMC 自動リターゲット `retarget_bvh_and_vmc_to_skinned_3d`、および PCF シャドウマップ＆HDRI IBL 対応 PBR 描画 `render_skinned_character_3d`（`ItemKind::SkinnedCharacter3D` / `EditCommand::SetSkinnedCharacter3D`）を実装
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🦴 #69 スケルタル 3D キャラクター」タブ、MCP `animate_skinned_3d_character` ツールを追加

### #70 3D ボリューメトリック VFX ＆ ノードベース・ビジュアル WGSL シェーダーエディタ
* `ve-core` / `ve-render`: Henyey-Greenstein 前方散乱付きレイマーチング霧・積雲・3D レーザー光カーテン・ミスティックオーラ `VolumetricVfxConfig` / `apply_volumetric_vfx_pass`（`Scene::volumetric_vfx` / `EditCommand::SetVolumetricVfx`）、5 種プリセット（水彩・CRT 走査線・エネルギーシールド六角グリッド・ボリューメトリック霧・クロマティックグリッチ）＆任意 DAG を Naga 検証対応 WGSL Compute へ自動コンパイルする `compile_visual_shader_graph_to_wgsl` / `compile_and_validate_visual_shader_graph`＆決定論 CPU ライブ評価 `apply_visual_shader_graph_pass`（`Scene::visual_shader_graph` / `EditCommand::SetVisualShaderGraph`）、および第 11 本目の組み込み WGSL シェーダー `VOLUMETRIC_RELIGHT_V130_WGSL`（全 11 本 Naga 一括静的検証済）を実装
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🌫 #70 3D ボリューメトリック＆ビジュアル WGSL エディタ」タブ（ミニノード図・生成 WGSL プレビュー・`shaders/*.wgsl` ホットリロード保存付）、MCP `build_visual_wgsl_shader_graph` ツールを追加

### #71 Voronoi 破砕（3D/2D 破壊シミュレーション）＆ 流体-剛体・クロス連成物理エンジン
* `ve-core` / `ve-render`: Sutherland-Hodgman 半平面クリッピングによる厳密 2D Voronoi 凸多角形分割 `generate_voronoi_cells_2d`、決定論 60Hz 剛体飛散＆床バウンス＆#58 Navier-Stokes 速度場 `(u, v)` 外力連成 `simulate_voronoi_fracture_at_time`、#58 流体→PBD クロス連成 `couple_cloth_config_with_fluid`、1-Undo 衝撃揺れキーフレームベイク `build_fracture_bake_keyframes_command`、および疑似 3D 押し出し厚み＋破断面ヒートグロー描画 `render_voronoi_fracture_item`（`ItemKind::VoronoiFracture` / `EditCommand::SetVoronoiFracture` / `Scene::fluid_coupling` / `EditCommand::SetFluidCoupling`）を実装
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「💥 #71 Voronoi 破砕＆流体連成物理」タブ、MCP `simulate_voronoi_fracture_and_coupled_physics` ツールを追加

### #72 フォトリアル・カメラ合成（深度/法線マップ駆動 3D リライティング ＆ OpenEXR 16-bit Multi-Channel 入出力）
* `ve-core` / `ve-render`: Pure-Rust IEEE-754 binary16 自前エンコード/デコード＋Predictor/Reorder/PackBits RLE 圧縮対応の OpenEXR 2.0 互換 16-bit Half-Float マルチチャンネル（`A/B/G/N.x/N.y/N.z/R/Z`）入出力 `encode_openexr_half_multichannel` / `decode_openexr_half_multichannel`、マルチライト Blinn-Phong 3D ポストリライティング＋Z-Depth 深度ボケ＆深度フォグ `apply_photo_relight_pass`（`Scene::photo_relight` / `EditCommand::SetPhotoRelight`）、およびノード合成空間への `CompositeNodeKind::ExrChannelExtract` / `CompositeNodeKind::Relight3D` ノード統合を実装
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「💡 #72 OpenEXR 16-bit＆3D リライティング」タブ＆ノード合成空間 EXR/Relight3D ノード追加/インスペクタ、MCP `composite_exr_multichannel_and_relight` ツール（第 13 ドメイン `v130_cinema3d_vfx`・**全 112 MCP ツール / 13 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v130_skinned_3d_volumetric_voronoi_and_exr_relight` を追加

## [12.0.0] - 2026-12-05

Cinema Color Science, HDR Mastering, Pro DAW & Typography 2.0 マイルストーン **v12.0（#65〜#68）** を実装し、ロードマップ累計 **68 項目達成・全 108 MCP ツール / 12 ドメイン・全 10 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #65 HDR マスタリング完成（ST 2084 PQ 1000–4000nit / ARIB STD-B67 HLG・MaxCLL/MaxFALL・Dolby Vision XML）
* `ve-core` / `ve-render`: `v120_studio` / `v120_render` モジュール — ST 2084 PQ (`linear_nits_to_pq_st2084` / `pq_st2084_to_linear_nits`) ＆ ARIB STD-B67 HLG (`linear_to_hlg_arib_b67` / `hlg_arib_b67_to_linear`) OETF/EOTF、ハイライトロールオフ `tonemap_hdr_nits_to_target`、SDR トリムパス同時プレビュー、MaxCLL/MaxFALL 実フレーム輝度解析 `analyze_hdr_luminance_from_linear_rgb` ＆ Nit キャリブレーション済み HDR Waveform スコープ `compute_hdr_nit_waveform`、Dolby Vision CMv4.0 互換 XML 書き出し `export_dolby_vision_compatible_xml`、FFmpeg HDR10/HLG メタデータ引数生成 `build_ffmpeg_hdr_mastering_args`、および第 10 本目の組み込み WGSL Compute シェーダー `HDR_COLOR_WARPER_WGSL`（Naga 一括静的検証済・`Scene::hdr_mastering` / `EditCommand::SetHdrMastering`）を実装
* `ve-app` / `ve-mcp`: Color Hub 内「🌈 HDR マスタリング＆Nit Waveform (#65)」タブ、MCP `master_hdr_and_analyze_cll` ツールを追加

### #66 プロ・カラリスト専用ツール群（トラッキング連動パワーウィンドウ・6×6 カラーワーパー・フィルムプリント 2383/3513）
* `ve-core` / `ve-render`: 対象アイテムのキーフレーム/位置変位へ自動追従する楕円・多角形・線形グラデーション Power Window（内側/外側独立露出・彩度・色温度 `PowerWindowGrade` / `evaluate_power_window_mask`）、6 色相×6 彩度リング双線形補間 2D 色度メッシュ `ColorWarperGrid`（4 プリセット付）、および H&D 特性曲線＋色素クロストーク行列による Kodak 2383 (D65/D55) / Fuji 3513 (D65) 銀塩フィルムプリント物理モデル `apply_film_print_stock_rgb` を `RenderGraph`（`ProColorist` パス・`Scene::pro_colorist` / `EditCommand::SetProColorist`）へ統合
* `ve-app` / `ve-mcp`: Color Hub 内「🎨 Power Window・カラーワーパー・2383 フィルム (#66)」タブ（6×6 色度ウェブキャンバス付）、MCP `grade_power_window_and_color_warper` ツールを追加

### #67 統合プロ DAW ミキサー ＆ ノンリニア音声編集（8-Band 視覚 EQ・STFT Phase Vocoder・サイドチェイン・STEM/AAF）
* `ve-core` / `ve-audio`: Pure-Rust Radix-2 FFT/IFFT ＆ リアルタイム対数 FFT スペクトラムアナライザ `compute_fft_spectrum_db`、RBJ 双二次フィルタによる 8 バンドパラメトリック EQ（`apply_parametric_eq_8` / `compute_eq_frequency_response_db`）、STFT 位相ボコーダーによるピッチ維持タイムストレッチ＆フォルマント保護ピッチシフト `phase_vocoder_time_stretch_mono` / `process_phase_vocoder_pcm`、ソフトニー対応サイドチェインコンプレッサー `apply_sidechain_compressor`、`AudioGraph` DSP 2 種追加（`"parametric_eq_8"` / `"phase_vocoder_pitch"`）、および Pro Tools / Audition 互換マルチトラック STEM WAV＋AAF JSON/XML マニフェスト一括書き出し `export_project_stems_and_aaf`（`Scene::pro_daw` / `EditCommand::SetProDaw`）を実装
* `ve-app` / `ve-mcp`: Audio Hub 内「🎚 統合プロ DAW ミキサー（8-Band EQ・Phase Vocoder・STEM/AAF）(#67)」タブ（視覚 EQ カーブ＋FFT スペクトラム重畳キャンバス付）、MCP `pro_daw_stretch_eq_and_stems` ツールを追加

### #68 高度タイポグラフィ ＆ モーショングラフィックス 2.0（縦書き/ルビ完全組版・幾何学リピーター・3D 面取り押し出し文字）
* `ve-core` / `ve-render`: 日本語縦書き完全組版エンジン `layout_vertical_ruby_columns` / `render_vertical_ruby_text`（右→左列組版・2 桁数字自動縦中横・長音/括弧 90° CW 回転・JIS X 4051 行頭/行末禁則処理・`<rb>漢字<rt>かんじ</rt></rb>` ＆ `｜漢字《かんじ》` ルビ自動配置、`TimelineItem::vertical_typography` / `EditCommand::SetVerticalTypography`）、`VectorShape` プロシージャル幾何学リピーター `evaluate_shape_repeater_instances` / `render_vector_shape_with_repeater`（Linear / Radial / Grid / Spiral＋スケール/不透明度減衰＆遅延出現アニメ、`TimelineItem::shape_repeater` / `EditCommand::SetShapeRepeater`）、および `Mesh3D` 多段面取りベベル付き 3D 押し出しジェネレータ `build_beveled_3d_text_mesh`（`bevel_size` / `bevel_segments`）を実装
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「✒ 縦書きルビ・幾何学リピーター・3D ベベル文字 (#68)」タブ、MCP `create_vertical_ruby_text_and_repeater` ツール（第 12 ドメイン `v120_hdr_daw_typography`・**全 108 MCP ツール / 12 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v120_hdr_color_warper_vertical_ruby_repeater_and_bevel` を追加

## [11.0.0] - 2026-11-27

Zero-Copy GPU Engine, Real-Time 8K & Native Studio Performance マイルストーン **v11.0（#61〜#64）** を実装し、ロードマップ累計 **64 項目達成・全 104 MCP ツール / 11 ドメイン・全 9 本組み込み WGSL シェーダー** へ到達しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更・完全オフライン完結）。

### #61 完全ゼロコピー GPU レンダリンググラフ（VRAM 常駐テクスチャ合成 ＆ WGSL 全パス連結）
* `ve-core` / `ve-render`: `perf_engine` / `gpu_v110` モジュール — 依存 DAG スケジューラ＆PCIe 転送削減試算 `build_gpu_render_graph_plan`（`Scene::gpu_graph` / `EditCommand::SetGpuRenderGraph`・8K タイリング判定）、第 9 本目の組み込み WGSL Compute シェーダー `ZERO_COPY_COMPOSITE_GRADE_WGSL`（IEEE-754 半精度ビットキャスト）、1 コマンドバッファ内で中間 CPU リードバック 0 回のまま合成・グレーディング→`SPATIAL_360_EQUIRECT_WGSL` を連続ディスパッチする `GpuZeroCopyRenderGraph`、および決定論 CPU フォールバック `execute_zero_copy_gpu_graph_or_cpu` / `benchmark_v110_zero_copy_graph`（全 9 WGSL シェーダー Naga 一括検証）を実装
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「⚡ ゼロコピー GPU グラフ (#61)」タブ、MCP `configure_gpu_render_graph` ツールを追加

### #62 適応解像度プロキシ自動切替 ＆ スマートバックグラウンド事前レンダリングスケジューラ
* `ve-core`: `AdaptivePlaybackConfig` / `AdaptiveScaleState`（EMA 指数移動平均＋ヒステリシス 1/1→1/2→1/4 自動スケール・停止時 1/1 フル解像度即復帰・`Project::adaptive_playback` / `EditCommand::SetAdaptivePlayback`）および 1 秒刻み複雑度ホットスポット解析・優先フレームキュー生成 `plan_smart_prerender_schedule` を実装
* `ve-app` / `ve-mcp`: `EditorApp` プレビュー描画ループへのリアルタイム適応スケーリング統合、Edit Hub 内「🎯 適応解像度 8K＆スマート先読み (#62)」タブ、MCP `manage_adaptive_playback_and_prerender` ツールを追加

### #63 大規模プロジェクト超軽量化（FastBin SHA-256 スナップショット・構造共有差分・メモリ監査＆コンパクション）
* `ve-core`: Pure-Rust RLE 圧縮＋FIPS 180-4 SHA-256 整合性検証付きバイナリスナップショット `VEFAST11`（`encode_project_fastbin` / `decode_project_fastbin` / `save_project_fastbin_to_folder` / `load_project_fastbin_from_folder` → `cache/project.fastbin`）、レイヤー単位構造共有差分 `compute_structural_layer_diff`、参照グラフ・Undo `Arc` 共有率・キャッシュ容量監査 `audit_project_memory`、および 1-Undo 未使用アセット＆キャッシュ整理 `compact_project_and_caches` を実装
* `ve-app` / `ve-mcp`: Deliver Hub 内「💾 超軽量 FastBin＆メモリ監査 (#63)」タブ、MCP `audit_and_compact_project_memory` ツールを追加

### #64 リアルタイム・パフォーマンスプロファイラ HUD ＆ 自動ボトルネック診断
* `ve-core` / `ve-render`: `ProfilerHudConfig` / `FrameProfileReport` / `RollingProfilerHistory`（直近 120 フレーム平均・p95・p99・推定 FPS・予算超過率）、パス別マイクロ秒実測＋キャッシュ統計収集 `RenderGraph::render_project_scene_profiled`、Pure-Rust ダークガラス HUD オーバーレイ `draw_profiler_hud_overlay`（予算バー・`GPU DIRECT` バッジ・`1/N` ドット・パス比率フレームグラフバー）、自動ボトルネック診断 `diagnose_timeline_bottlenecks`、および安全な 1-Undo 非破壊最適化 `build_auto_optimize_scene_commands`（`Project::profiler_hud` / `EditCommand::SetProfilerHud`）を実装
* `ve-app` / `ve-mcp`: Deliver Hub 内「📈 プロファイラ HUD＆自動診断 (#64)」タブ（ミニフレームグラフ＋1-Undo 最適化ボタン）、MCP `profile_timeline_bottlenecks`（第 11 ドメイン `v110_performance_gpu`・**全 104 MCP ツール / 11 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v110_zero_copy_gpu_graph_adaptive_fastbin_and_profiler_hud` を追加

## [10.1.0] - 2026-11-27

v10.0.0 公開後の**パフォーマンス最適化 ＆ メモリ軽量化ハードニング**を実施し、あわせて次期ロードマップ **v11.0〜v14.0（#61〜#76）** を `docs/future_features.md` へ策定しました（Pure Rust / ゼロ `unsafe` / `Cargo.toml`・`Cargo.lock` 無変更）。

### パフォーマンス最適化 ＆ メモリ軽量化
* **Undo/Redo メモリ約 50% 削減（`ve-core`）:** `CommandBus` の `UndoRecord` を `Arc<Project>` 化し、連続編集時の隣接スナップショット（`prev.after == cur.before`）を自動共有（200 段 Undo 時の保持スナップショット数を 400 → 201 へ約半減・`unique_snapshot_count()` 計測 API 追加）。
* **RAM プレビュー 50% 省メモリ ＆ 60fps 再生時ゼロクローン化（`ve-app` / `ve-render`）:**
  * `RamPreviewManager` のキャッシュ格納形式を 16 B/px `LinearImage` から 8 B/px `PackedRamFrame`（`Rgba16Float`）へ移行し、RAM 消費量を厳密に **50% 削減**（640×360×96 枚: 340 MiB → 170 MiB、1080p×96 枚: 3.1 GiB → 1.55 GiB）。
  * `WgpuPreviewPipeline::upload_rgba16f_process_and_present` を追加し、RAM キャッシュヒット時は f32↔f16 再変換ゼロで直接 GPU テクスチャへ転送。
  * `EditorApp::update` に `needs_target_update` / `try_update_center_frame_fast` を導入し、待機中・通常再生中の毎フレーム `Project` / `proxy_paths` / `WaveformPeaks` ディープクローンを完全排除。
  * ワーカーの `RenderGraph` に `active_revision` 同期（区間木 $O(\log N)$ 有効化）を追加し、`set_project_folder` / `register_proxy` の同一値再登録ガードにより毎フレーム `lut_cache` と常駐 `VideoStreamDecoder` が破棄されるボトルネックを解消。
* **テキスト描画 省メモリ BBox LRU キャッシュ ＆ 外接矩形縁取り最適化（`ve-render`）:**
  * `TextRenderer` に透過領域を切り落とした省メモリ BBox LRU キャッシュ（上限 64 エントリ / 16 MiB）を追加し、静的字幕および文字ごとアニメーション完了後の定常フレームを O(1) 再利用（ビット完全一致）。
  * `apply_text_style` の縁取り膨張およびドロップシャドウ抽出を `alpha_bounds` 外接矩形範囲のみへ限定し、キャッシュミス時も透過領域走査を完全スキップ。
* **RenderGraph・ピクセル合成・ブラー・回転・色調/スコープ高速化（`ve-render`）:**
  * `lut_cache` を `Arc<CubeLut3D>` 化し毎フレーム ~431 KB の 3D LUT クローンを排除、`ItemKind::VtuberAvatar` カスタム PNG を `png_cache` 経由へキャッシュ化、`render_project_scene_cached_rgba8` にリビジョン別シーン署名キャッシュを追加、`render_frame_batch_parallel` で区間木 $O(\log N)$ を有効化。
  * `LinearImage::blend_with_mode` / `apply_track_matte` のモード・不透明度分岐をループ外へホイスト、`to_rgba8_srgb` / `write_rgba16f_bytes` の `chunks_exact_mut` 直接書き込み化、`box_blur_separable` 中央領域のクランプ分岐排除、`rotate_linear_image` の行定数ホイスト＋境界内直接参照化、`apply_scene_color_grade` の中立ガンマ `powf(1.0)` スキップ、および `compute_video_scopes` の 8193 段 LUT 化を実施。
* **回帰テスト拡充:** `crates/render/tests/perf_lightweight_regression.rs` および `CommandBus` `Arc` 共有テスト・`RamPreviewManager` 8 B/px 検証を追加。

### 次期ロードマップ策定（`docs/future_features.md`）
* **v11.0〜v14.0（#61〜#76）** を追加（v11.0: ゼロコピー GPU グラフ＆適応 8K エンジン / v12.0: HDR 4000nit＆パワーウィンドウ＆Phase Vocoder DAW＆縦書き・ルビ / v13.0: glTF・VRM スキニング＆ビジュアル WGSL シェーダー＆Voronoi 破壊＆EXR 16-bit / v14.0: ブランドデザインシステム＆スタイル学習 120+ MCP＆WASM v2＆長期運用 WCAG AAA）。

## [10.0.0] - 2026-11-25

Spatial Computing, Physics Fluids & Autonomous Cinema OS 最終マイルストーン v10.0（#57〜#60）をすべて実装し、**全 60 ロードマップ項目を完全達成**しました（Pure Rust / ゼロ `unsafe` / ゼロ追加依存・**全 100 MCP ツール / 10 ドメイン**）。

### #57 360° 全天球動画（OverCapture / Tiny Planet / 水平ロック）＆ ステレオスコピック空間 3D ビデオ編集
* `ve-core` / `ve-render`: `spatial_video` / `v100_render` モジュール — Equirectangular ⇔ 透視投影リフレーム（`OverCapture`）・逆ステレオ投影（`TinyPlanet`）・全天球レビュー（`EquirectangularReview`）の厳密逆射影関数 `project_screen_to_equirect_uv`、ジャイロ時系列サンプルからの指数平滑化水平ロック `evaluate_horizon_locked_euler`、および Side-by-Side / Top-and-Bottom / Red-Cyan アナグリフ / 単眼 L・R ステレオスコピック空間 3D パス `render_spatial_360_and_stereo_pass`（`Scene::spatial_video` / `EditCommand::SetSpatialVideo`）を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🌐 360° 全天球動画＆空間 3D (#57)」タブ、MCP `configure_360_overcapture_and_horizon_lock` / `configure_stereoscopic_spatial_3d` を追加

### #58 決定論 2D Navier-Stokes 流体（煙・炎・インク）＆ クロス物理 ＋ 3D シャドウマップ / HDRI IBL
* `ve-core` / `ve-render`: `fluid_cloth` / `v100_render` / `mesh3d_render` モジュール — Jos Stam 安定法 2D オイラー格子流体ソルバー `simulate_fluid_2d_at_time`（移流・暗黙拡散・渦度閉じ込め・圧力ポアソン反復・`ItemKind::FluidSim` / `EditCommand::SetFluidSim`）、構造・せん断・曲げ距離拘束付き決定論 PBD クロス物理ソルバー `simulate_cloth_pbd_at_time`（`ItemKind::ClothSim` / `EditCommand::SetClothSim`）、および 2 パス直交デプスシャドウマップ（3×3 / 5×5 PCF ソフトシャドウ＋地面シャドウキャッチャー）＆ Equirectangular プロシージャル HDRI 拡散/鏡面 IBL `sample_hdri_ibl` / `render_mesh_data_pbr_with_adv`（`Scene::lighting_3d_adv` / `EditCommand::SetLighting3DAdv`）を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🔥 2D 流体・クロス物理＆3D シャドウ/HDRI IBL (#58)」タブ、MCP `add_or_update_fluid_simulation` / `add_or_update_cloth_simulation` / `configure_3d_shadows_and_hdri_ibl` を追加

### #59 BVH / 動画シルエット モーションキャプチャ → 2D / 3D リグ自動リターゲット（足接地ロック付）
* `ve-core`: `mocap_retarget` モジュール — Pure-Rust 標準 `.bvh`（`HIERARCHY` / `MOTION`）パーサ `parse_bvh`＆3D 順運動学 `evaluate_bvh_world_joints`、前景シルエット RGBA8 からの 7 関節 2D 骨格姿勢推定 `extract_silhouette_pose_from_rgba8`、ボーン長比率スケーリング＋足滑り防止 Foot Skate Locking IK リターゲット `retarget_bvh_to_rig2d` / `retarget_silhouette_sequence_to_rig2d`、および 1-Undo キーフレームベイク `build_mocap_retarget_bake_commands` を実装
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🏃 BVH / シルエットモキャップ＆足接地リターゲット (#59)」タブ、MCP `import_bvh_mocap_and_retarget` / `extract_silhouette_mocap_pose` を追加

### #60 LAN 分散レンダーファーム ＆ 自律 AI シネマプロデューサー（台本→絵コンテ・A/B 自動編集・視聴維持率予測・全 100 MCP ツール）
* `ve-core`: `cinema_os` モジュール — Pure-Rust RFC 2104 `hmac_sha256_hex`（RFC 4231 公式テストベクター検証済）、重み比例チャンク分割＆署名検証 `plan_render_farm_chunks` / `verify_chunk_hmac`、非ブロッキングローカル HTTP/1.1 コーディネータ `RenderFarmCoordinatorServer`、FFmpeg 無劣化 concat マニフェスト `build_farm_concat_manifest`（`Project::render_farm` / `EditCommand::SetRenderFarm`）、さらに台本→絵コンテ構造解析＆プレイアブルアニマティック 1-Undo 自動構築 `parse_script_to_storyboard` / `build_storyboard_animatic_commands`、秒別視聴維持率カーブ予測＆離脱診断 `analyze_viewer_retention`、戦略別 A/B 自動編集バリアント生成 `build_ab_edit_variant_command` を実装
* `ve-app` / `ve-mcp`: AI & Collab Hub 内「🎬 自律 AI シネマプロデューサー (#60)」タブ（維持率グラフ可視化付）・Deliver Hub 内「🖥 LAN 分散レンダーファーム (#60)」タブ、MCP `manage_lan_render_farm` / `produce_storyboard_animatic_from_script` / `predict_retention_and_generate_ab_variants`（第 10 ドメイン `v100_spatial_cinema_os`・**全 100 MCP ツール完全体系化**）、およびゴールデン視覚回帰テスト `golden_v100_spatial_360_fluid_cloth_ibl_and_mocap_determinism` を追加

### v10.0.0 品質・性能総仕上げ ＆ リリース準備ハードニング
* **大規模ファイル分割リファクタリング（公開 API 互換 100%）:** `crates/core/src/command/`（`mod.rs` / `apply.rs` / `tests.rs`）、`crates/render/src/graph/`（`mod.rs` / `effects.rs` / `tests.rs`）、`crates/app/src/timeline/`（`mod.rs` / `actions.rs` / `tests.rs`）へ責務別分割整理
* **GPU / WGSL コンピュート高速化 ＆ CPU ホットパス最適化:** `crates/render/src/gpu_v100.rs` に `SPATIAL_360_EQUIRECT_WGSL`・`FLUID_2D_ADVECTION_WGSL` コンピュートシェーダーと `GpuV100ComputePipeline`・全 8 本組み込み WGSL シェーダー Naga 一括検証器 `validate_all_builtin_wgsl_shaders` を追加（VFX Hub GPU パネルへ統合）。さらに 360° CPU パスへフレーム単位事前計算 `RotationYprMatrix` ＆ ゼロクローン借用を導入し毎ピクセルの三角関数再計算を排除
* **全機能統合 E2E ＆ 100 MCP ツール耐障害性監査:** `crates/render/tests/e2e_v100_full_suite.rs`（v7.0〜v10.0 全コマンド Undo/Redo＆`history.jsonl` クラッシュ完全復旧・レガシー v0.1 JSON 後方互換ロード・全 8 WGSL シェーダー検証・全載せシーン 4 スレッド並列描画ビット完全一致）および `v100_mcp_all_100_tools_schema_audit_and_error_resilience` を追加
* **マルチ OS リリース整備:** `.github/workflows/release.yml` の macOS `.app` `Info.plist` バージョンをリリースタグ連動（既定 `10.0.0`）＆ `CHANGELOG.md` 同梱対応へ更新し、`docs/architecture.md` を v10.0.0 最新構成へ刷新

## [9.0.0] - 2026-11-25

Live Broadcast, VTuber & Hardware Ecosystem マイルストーン v9.0（#53〜#56）をすべて実装し、全 56 ロードマップ項目を完全達成しました（Pure Rust / ゼロ `unsafe` / ゼロ追加依存・全 **90 MCP ツール** / 9 ドメイン）。

### #53 ライブスイッチャー ＆ NLE 同時収録（RTMP / SRT / スティンガー遷移 / `.veproj` 同時生成）
* `ve-core` / `ve-media` / `ve-render`: `live_switcher` / `ffmpeg` / `v90_render` モジュール — PGM/PVW 2 バス放送ライブスイッチャー `LiveSwitcherConfig`（`EditCommand::SetLiveSwitcher`）、6 種アルファ付きスティンガー遷移コンポジタ `render_live_stinger_transition`＆放送タリー HUD `draw_live_tally_hud`、URL スキーム厳格検証付き FFmpeg サイドカー RTMP/RTMPS/SRT＋ローカル MKV ISO tee 引数ビルダー `build_live_stream_ffmpeg_args`、およびスイッチング履歴を 1-Undo NLE タイムライン＆編集用 `.veproj` JSON へ同時生成する `build_live_switcher_veproj_commands` / `export_live_session_veproj_json` を実装
* `ve-app` / `ve-mcp`: Deliver Hub 内「📡 ライブスイッチャー＆NLE 同時収録 (#53)」タブおよび MCP `live_switcher_and_broadcast` ツールを追加

### #54 VTuber 2D 三角メッシュ変形（ブレンドシェイプ）・Verlet 物理揺れ・UDP OSC / VMC 顔トラッキング連携
* `ve-core` / `ve-render`: `vtuber_rig` / `v90_render` モジュール — Pure-Rust OSC 1.0 バイナリコーデック `encode_osc_message` / `decode_osc_packet`（`#bundle` 対応）、VMC プロトコル変換 `apply_vmc_osc_message_to_blendshapes`（クォータニオン→オイラー角）、非ブロッキングローカル UDP 受信機 `VmcUdpReceiver`、2D 三角グリッドメッシュ生成＆擬似 3D ブレンドシェイプ変形 `deform_vtuber_mesh`、距離拘束付き 60Hz 決定論 Verlet 物理チェイン `simulate_verlet_hair_chain`、重心座標アフィンテクスチャラスタライザ `render_vtuber_avatar`（`ItemKind::VtuberAvatar` / `EditCommand::SetVtuberAvatar`・4 内蔵プリセット＋カスタム PNG 対応・`vt_yaw`〜`vt_blink_r` 1-Undo キーフレームベイク `build_vtuber_vmc_bake_command`）を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🦊 VTuber 2D メッシュ＆Verlet＆VMC (#54)」タブおよび MCP `vtuber_mesh_physics_and_vmc` ツールを追加

### #55 OSC / MIDI-over-UDP / Stream Deck WebSocket ハードウェアコントローラー連携
* `ve-core`: `hardware_ctrl` モジュール — Pure-Rust FIPS 180-4 SHA-1 `sha1_digest` ＆ RFC 6455 WebSocket ハンドシェイク／マスク付きテキストフレームコーデック（公式テストベクター検証済）、生 MIDI / RTP-MIDI-over-UDP パーサ `parse_midi_udp_packet`、3 プロトコル統合非ブロッキングローカルサーバー `HardwareBridgeServer`（OSC UDP + MIDI UDP + Stream Deck WebSocket）、4 種プリセット `HardwareControllerPreset`、および `CommandBus` 統合ディスパッチャ `map_hardware_event_to_outcome`（`EditCommand::SetHardwareController`）を実装
* `ve-app` / `ve-mcp`: AI & Collab Hub 内「🎛 OSC / MIDI / Stream Deck ハードウェア連携 (#55)」タブおよび MCP `hardware_controller_osc_midi_deck` ツールを追加

### #56 ローカル スマート DAM（代表色/BPM/LUFS 索引・類似ショット検索・スマートビン・一括自動再リンク）
* `ve-core`: `smart_dam` モジュール — 先頭 64KiB＋サイズによる FIPS 180-4 SHA-256 指紋算出 `compute_file_head_fingerprint`、5 色ドミナントパレット・暖色度・Sobel エッジ密度・16 次元 L2 正規化特徴ベクトル抽出 `extract_visual_features_from_rgba8`、コサイン類似度検索 `find_similar_shots`、条件式スマートビン `evaluate_smart_bin`（4 標準スマートビン内蔵）、およびドライブ移動・リネーム後の行方不明素材を SHA-256 指紋優先で 1-Undo 一括自動再リンクする `relink_missing_assets_from_dir` / `build_relink_assets_command`（`EditCommand::SetSmartDamIndex` / `RelinkAssets`）を実装
* `ve-app` / `ve-mcp`: Edit Hub 内「🗂 ローカル スマート DAM (#56)」タブ（5 色スウォッチ表示付）、MCP `smart_dam_search_and_relink`（`v90_broadcast_ecosystem` ドメイン追加・全 **90 MCP ツール**）、およびゴールデン視覚回帰テストを追加

## [8.0.0] - 2026-11-25

Pro Cinema VFX, Motion Foundry & Audio Restoration マイルストーン v8.0（#49〜#52）をすべて実装し、全 52 ロードマップ項目を完全達成しました（Pure Rust / ゼロ `unsafe` / ゼロ追加依存・全 **86 MCP ツール** / 8 ドメイン）。

### #49 4 点平面トラッカー（Planar Homography Tracker）＆ エッジ吸着キーフレームロトブラシ
* `ve-core` / `ve-render`: `v80_vfx` / `v80_render` モジュール — 8×8 ガウス消去法による一般四辺形 $3\times 3$ 射影ホモグラフィソルバー `solve_quad_to_quad_homography`、4×4 グリッドパッチ ZNCC＋サブピクセル放物線補間＋RANSAC 外れ値除去による `estimate_homography_ransac` / `track_planar_quad_in_scene`、および `pin_tl_x`〜`pin_bl_y` キーフレームを 1-Undo `EditCommand::Batch` へ焼き込む `build_planar_track_corner_pin_command`（`TimelineItem::eval_corner_pin` で `RenderGraph` 毎フレーム評価）を実装
* `ve-core` / `ve-render`: Sobel 勾配強度マップ `compute_sobel_edge_magnitude`・輪郭頂点エッジ吸着 `snap_roto_vertices_to_edges`・オプティカルフロー時間軸伝播 `propagate_roto_brush_in_scene`・非破壊キーフレームロト `RotoBrushConfig`（`EditCommand::SetRotoBrush`）を `RenderGraph` マスクパスへ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🎯 4 点平面トラッカー＆ロトブラシ (#49)」タブ（4 隅直接ドラッグ可能キャンバス付）および MCP `planar_track_and_roto_brush` ツールを追加

### #50 SVG `<path>` インポート＆パスモーフィング・Text-on-Path・ディスプレイスメント/グリッドワープ
* `ve-core` / `ve-render`: `motion_foundry` / `v80_render` モジュール — `M/m/L/l/H/h/V/v/C/c/S/s/Q/q/T/t/A/a/Z/z` 全コマンドおよび SVG F.6 楕円弧→3 次ベジェ厳密変換に対応する Pure-Rust SVG `<path>` パーサ `parse_svg_path_to_vertices`（6 標準プリセット `SvgShapePreset`）、等弧長リサンプリング＆頂点数正規化モーフィング `morph_paths_equal_arclength`（`ItemKind::SvgMorph` / `EditCommand::SetSvgMorph` / `render_svg_morph`）、3 次曲線接線回転追従タイポグラフィ `TextOnPathConfig`（`EditCommand::SetTextOnPath` / `render_text_on_path`）、および Catmull-Rom 4×4 双三次グリッドワープ＋5 プリセット＋自己輝度ディスプレイスメント `WarpDisplaceConfig`（`EditCommand::SetWarpDisplace` / `apply_warp_and_displacement`）を `RenderGraph` へ統合
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「✒ SVG モーフィング＆Text-on-Path＆ワープ (#50)」タブおよび MCP `svg_morph_text_path_and_warp` ツールを追加

### #51 シネマ光学 VFX（擬似深度ボケ Rack Focus・ゴッドレイ・Brown-Conrady レンズ歪み補正＆物理色収差）
* `ve-core` / `ve-render`: `v80_vfx` / `v80_render` モジュール — 3 種擬似深度モード（チルトシフト／中央放射／輝度顕著性）＋Fibonacci 多角形絞り羽根（0=真円 / 5〜9 角）玉ボケの Rack Focus、放射状オクルージョンサンプリングによる体積光ゴッドレイ、および Brown-Conrady 放射/接線歪みモデル（$k_1, k_2, p_1, p_2$・自動ズーム補償）＆RGB 波長分散色収差を統合した `OpticalVfxConfig`（4 プリセット `OpticalVfxPreset` / `EditCommand::SetOpticalVfx` / `apply_cinema_optical_vfx`）を `RenderGraph` ポストプロセス段へ統合（A/B Bypass 連動対応）
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🎥 シネマ光学 VFX (#51)」タブおよび MCP `cinema_optical_vfx` ツールを追加

### #52 オーディオ修復（ハム除去/デクリック/適応 De-Reverb）＆ ADR カウント収録 ＆ 5.1 / FOA Ambisonics バス
* `ve-audio` / `ve-core` / `ve-render`: `restoration` / `v80_vfx` / `v80_render` モジュール — 2 段縦続 RBJ ノッチ IIR 50/60Hz 高調波電源ハム除去 `apply_hum_removal`（`hum_remove`・20dB 超減衰検証済）・2 次差分 MAD 外れ値検出＋3 次エルミート補間デクリック `apply_declick`（`declick`）・2 バンド適応後期残響エンベロープ減算 `apply_adaptive_dereverb`（`dereverb`）を `apply_audio_effect` へ統合。さらに 3-2-1 1kHz 同期ビープ合成 `synthesize_adr_preroll_beeps`・タイムラインキュー配置 `build_adr_cue_timeline_commands`・プレビュー 3-2-1 映像ストリーマ HUD `draw_adr_countdown_streamer`（`AdrSessionConfig` / `EditCommand::SetAdrSession`）、および ITU-R BS.775 5.1ch サラウンド（`encode_stereo_to_51_surround` / `downmix_51_to_stereo_itu`）＆1 次 Ambisonics FOA B-Format AmbiX（`W,Y,Z,X` SN3D/ACN 回転＆バイノーラル復号 `encode_stereo_to_foa_ambix` / `rotate_foa_ambix` / `decode_foa_ambix_to_binaural_stereo`）＋マルチチャンネル PCM16 WAV 出力 `write_multichannel_wav_file`（`SpatialBusConfig` / `EditCommand::SetSpatialBus`）を実装
* `ve-app` / `ve-mcp`: Audio Hub 内「🎙 オーディオ修復・ADR・5.1/FOA 空間バス (#52)」タブ（360° 空間音場レーダー付）、MCP `audio_restoration_adr_spatial_bus`（`v80_cinema_audio` ドメイン追加・全 **86 MCP ツール**）、およびゴールデン視覚回帰テストを追加

## [7.0.0] - 2026-11-25

Unified Studio UX & Core Architecture vNext マイルストーン v7.0（#45〜#48）をすべて実装し、全 48 ロードマップ項目を完全達成しました（Pure Rust / ゼロ `unsafe` / ゼロ追加依存・全 **82 MCP ツール**）。また、`docs/future_features.md` を次世代ロードマップ **v8.0〜v10.0（#49〜#60・全 60 項目）** へ拡張しました。

### #45 役割別 6 スタジオ Hub UX 統合 ＆ `Ctrl+K` ファジー検索コマンドパレット
* `ve-core`: `studio_hub` モジュール — 制作ロール別の 6 スタジオ Hub（`StudioHubId`: `Edit` / `VfxMotion` / `Color` / `Audio` / `AiCollab` / `Deliver`）、日英バイリンガル＋ロードマップ番号 `#1`〜`#48`＋ショートカットヒント付き全コマンドカタログ `STUDIO_PALETTE_CATALOG`、MRU 優先度付き決定論ファジー検索 `fuzzy_search_commands`、および `EditorAction::OpenCommandPalette`（`Ctrl+K` / `Ctrl+Shift+P`）を追加
* `ve-app` / `ve-mcp`: 現行 3 空間（メイン編集・モーション合成・ノード合成）を完全維持したまま、トップバーの `v0.9`〜`v6.0` 個別ボタン群を 6 スタジオ Hub 統合ウィンドウ＋`Ctrl+K` モーダルコマンドパレット `V70StudioHubState` へ機能ゼロ欠落で再編成し、MCP `studio_hub_and_command_palette` ツールを追加

### #46 内蔵 MCP モジュール分割リファクタリング（ドメイン別サブモジュール整理 ＆ 全 82 ツール）
* `ve-mcp`: 12,000 行超に肥大化した単一 `crates/mcp/src/tools.rs` を 6 スタジオ Hub 対応のドメイン別サブモジュール（`crates/mcp/src/tools/{mod,edit_nle,vfx_motion,color_finishing,audio_voice,ai_collab,deliver_system,v70_unified,tests}.rs`）へ完全分割。既存 78 ツールの JSON スキーマ＆動作互換を 100% 維持したまま v7.0 新規 4 ツールを追加し、ドメイン別カタログ統計＆検索 API `tool_domain_catalog` および MCP `mcp_catalog_introspect` を実装

### #47 GPU-Resident 4K/8K 合成フレームプール ＆ WGSL ブレンド/マスク/色管理高速パス
* `ve-render`: `gpu_v70` モジュール — 解像度＆フォーマット別バケット・VRAM/RAM 予算上限・LRU 自動 Eviction・再利用ヒット率計測を備えた `ResidentFramePool` を `RenderGraph` のレイヤー合成バッファ管理へ統合。さらに IEEE-754 `f16` パック＆64 MiB ストライプ分割で標準 `wgpu` ストレージ上限下でも 4K/8K 動作する `@compute @workgroup_size(8, 8)` シェーダー `FAST_BLEND_MASK_WGSL`＆`FAST_ACES_COLOR_MGMT_WGSL`（`naga` 静的検証済）、ヘッドレス GPU パイプライン `GpuV70FastPipeline`、および決定論的 CPU フォールバック（`execute_v70_blend_mask_or_cpu` / `execute_v70_aces_or_cpu`）を実装
* `ve-app` / `ve-mcp`: VFX & Motion Hub 内「⚡ #47 GPU 4K/8K プール＆高速パス」パネルおよび MCP `gpu_v70_frame_pool` を追加

### #48 大規模タイムライン最適化（10,000+ クリップ区間木 $O(\log N)$）＆ プロキシ⇔原本 TC 自動コンフォーム ＆ A/B スプリット比較ビュー
* `ve-core` / `ve-render` / `ve-app` / `ve-mcp`: フラット配列型 Augmented Interval Tree `SceneIntervalIndex` / `CachedSceneIntervalIndex`（構築 $O(N \log N)$・時刻刺し/範囲検索 $O(\log N + K)$、12,000 クリップ上で線形走査と 100% 順序一致検証済）を `RenderGraph`・`TimelineState`（ビューポートカリング＆スナップ最適化）・MCP `get_timeline_range` へ統合
* `ve-core` / `ve-media` / `ve-app`: `ffprobe` からの SMPTE 開始タイムコード＆リール名自動抽出（`MediaProbe.start_timecode` / `reel_name`）、インポート時 `Project::conform_meta` 自動記録、およびリール名正規化＋開始タイムコード差分からクリップの `asset_id`＆`source_offset` を 1-Undo 自動変換する `plan_timeline_conform` / `build_timeline_conform_command`（`EditCommand::SetAssetConformMeta` / `ConformClipSource`）を実装
* `ve-core` / `ve-render` / `ve-app` / `ve-mcp`: 垂直・水平・斜めワイプ＆差分強調（未グレーディング Bypass / 静止画フリーズ A / 参照タイムコード / 別シーン比較）の `AbCompareConfig`（`EditCommand::SetAbCompare`）・`compose_ab_split_linear`・`render_ab_compare_scene`・プレビューキャンバス上での分割線直接ドラッグ操作（`Alt+W` トグル対応）、および MCP `timeline_index_conform_ab`（全 **82 MCP ツール**）＋ゴールデン視覚回帰テストを追加

## [6.0.0] - 2026-11-22

クリエイター Pro スタジオマイルストーン v6.0（#41〜#44）をすべて実装し、全 44 ロードマップ項目を完全達成しました（Pure Rust / ゼロ `unsafe` / ゼロ追加依存・全 **78 MCP ツール**）。

### #41 データ駆動モーショングラフィックス＆インフォグラフィック・チャートエンジン
* `ve-core` / `ve-render`: `data_viz` / `v60_render` モジュール — CSV/JSON データ（`parse_chart_csv`・オプション HEX 色指定）から 4 種の決定論アニメーションチャート（棒グラフ `BarChart`・トレンド折れ線＆エリア `LineChart`・ドーナツ割合 `DonutChart`・KPI ロールアップカウンター `KpiCounter`）を Cubic Ease-Out 演出＋5×7 ビットマップ数値・ラベル付きで描画する `render_data_chart`・`ItemKind::DataChart`・`EditCommand::SetDataChart` を `RenderGraph`（スピードランプ＆プレビューギズモ対応）へ統合
* `ve-app` / `ve-mcp`: v6.0 クリエイター Pro「📊 #41 チャート」タブ（CSV エディタ＆ミニプレビュー付）および MCP `data_chart_motion_graphics` を追加

### #42 非破壊 VFX ペイント ＆ クローンスタンプ / ワイヤー・不要物消し（Inpainting）＆ プライバシー秘匿ぼかし
* `ve-core` / `ve-render`: `vfx_paint` / `v60_render` モジュール — クリップ単位の非破壊ベクターペイント設定 `TimelineItem::vfx_paint`（`EditCommand::SetVfxPaint`）と 4 種ツール（Write-On アニメーション対応 `BrushGlow`・バイリニアフェザー複製 `CloneStamp`・ストローク法線＆周囲 8 方向クリーン境界補間による `WireEraseInpaint`・局所モザイク平均化 `BlurRedact`）を `RenderGraph` のアイテム後段パス `apply_vfx_paint` へ統合
* `ve-app` / `ve-mcp`: 直接ドラッグ描画可能な正規化スケッチパッド付き「🖌 #42 VFXペイント」タブおよび MCP `vfx_paint_and_inpaint` を追加

### #43 マルチトラック・ポッドキャスト＆コラボ実況オート編集エンジン
* `ve-audio`: `podcast_studio` モジュール — 複数話者ステレオ PCM を 50ms ブロック RMS＋無音ゲート＋ギャップ結合で解析し、アクティブ話者ターン区間および `-16 LUFS` 推奨ゲインを算出する `analyze_podcast_speakers`、滑らかな短期 AGC＋True-Peak `-1.0 dBTP` リミッターで話者ごとの声量ムラを揃える `apply_podcast_voice_leveler`、さらに話者マーカー・カメラ自動切替 Hold キーフレーム・音声フェーダー均一化を 1-Undo `EditCommand::Batch` へ組み立てる `build_podcast_auto_switch_commands` を実装
* `ve-app` / `ve-mcp`: 「🎙 #43 ポッドキャスト」タブおよび MCP `podcast_auto_director` を追加

### #44 プロ・マルチプラットフォーム自動リフォーマット＆1 クリック納品バンドルパッケージャー
* `ve-core` / `ve-mcp` / `ve-app`: `multi_deliver` モジュール — 1 本のマスターシーンから 4 プラットフォーム（YouTube 16:9・Shorts/Reels 9:16・Square 1:1・Cinema 4K）向けに中央リフレーム・縦動画セーフゾーン字幕折り返し・LUFS 目標を自動最適化した派生シーンを生成する `build_reformatted_scene_command` と、全派生シーン JSON・媒体別 SRT・YouTube チャプター・`1280×720` 高 CTR サムネイル PNG・CMX 3600 EDL・FCPXML v1.10・放送 QC レポート JSON・`manifest.json` を 1 クリックで束ねて出力する納品パッケージャー（GUI「📦 #44 マルチ納品」タブ＆MCP `multi_platform_packager`・全 **78 MCP ツール**）を実装

## [5.0.0] - 2026-11-21

プロフィニッシング＆モーションリギング＆スマート音響マイルストーン v5.0（#37〜#40）をすべて実装し、全 40 ロードマップ項目を完全達成しました（Pure Rust / ゼロ `unsafe` / ゼロ追加依存・全 **74 MCP ツール**）。

### #37 2D スケルトンボーン ＆ 2-Bone IK パペットリギングエンジン
* `ve-core` / `ve-render`: `rigging` / `rig_render` モジュール — 10 ボーン標準ヒューマノイド階層 FK・余弦定理による解析的 2-Bone 逆運動学 `solve_two_bone_ik`・髪/リボン二次物理スウェイ・4 種モーションプリセット（`IdleBreathe` / `WaveHello` / `NodTalk` / `DanceBounce`）・`ItemKind::RiggedPuppet`＆`EditCommand::SetRig2D` を `RenderGraph`（アンチエイリアスカプセル＋ボーン/IK オーバーレイ）へ統合
* `ve-app` / `ve-mcp`: ライブスケルトン可視化付き「🦴 2D ボーン＆IK」タブおよび MCP `rig2d_puppet_control` を追加

### #38 オフライン自動プロシージャル BGM コンポーザー（音楽理論・マルチトラック 48kHz WAV ＆ 小節マーカー同期）
* `ve-audio`: `bgm_composer` モジュール — 著作権フリー完全オフラインで 6 ジャンル（Lo-Fi チルホップ・アップビートポップ・シネマティック壮大・サイバーシンセウェーブ・爽やかアコースティック・サスペンスパルス）のドラム・ベース・デチューンステレオコードパッド・メロディ＆エコーを 48kHz 放送安全リミット付きステレオ合成し、正確な拍／小節マーカー時刻を同時生成する `compose_bgm_track` を実装
* `ve-app` / `ve-mcp`: 「🎼 自動BGM作曲」タブ（小節マーカー 1-Undo 同時配置）および MCP `offline_bgm_composer` を追加

### #39 スピードランプ（Time-Remapping 解析積分曲線）＆ 自動シーンカット検出（Scene Edit Detection）
* `ve-core` / `ve-render`: `speed_ramp` / `rig_render` モジュール — 5 プリセット（`BulletTimeDip` / `RampUpHero` / `EaseInSlowMo` / `FlashBurst` 等）＆カスタムノットの厳密解析積分タイムリマップ `evaluate_speed_ramp_source_time`（`TimelineItem::speed_ramp`・`EditCommand::SetSpeedRamp`）を `TimelineItem::evaluate_source_time_sec`＆`RenderGraph` へ統合。さらに 64 ビン RGB ヒストグラム χ² 距離＋輝度変化によるショット境界自動検出 `detect_scene_cuts_in_scene` および 1-Undo マーカー＆自動分割コマンドビルダー `build_scene_cut_commands` を実装
* `ve-app` / `ve-mcp`: 速度曲線グラフ＆検出カット一覧付き「⚡ 速度曲線＆カット検出」タブおよび MCP `speed_ramp_and_scene_detect` を追加

### #40 プロ・シネマフィニッシング（35mm ハレーション・アナモルフィックフレア・グレイン・バーンイン）＆ CMX 3600 EDL / FCPXML v1.10 書き出し
* `ve-core` / `ve-render`: `finishing` / `finishing_render` モジュール — 35mm フィルムハレーション（高輝度赤橙光学散乱）・双方向指数ストリーク型アナモルフィック水平レンズフレア・オーガニック 35mm グレイン・周辺ビネット・2.39:1/1.85:1/4:3 レターボックス・SMPTE タイムコード＆透かしバーンイン HUD（`apply_cinema_finishing` / `EditCommand::SetCinemaFinishing`）を `RenderGraph` 最終段へ統合。さらに業界標準 **CMX 3600 EDL**（`export_cmx3600_edl`）および **Final Cut Pro XML v1.10**（`export_fcpxml_v10`）書き出しを実装
* `ve-app` / `ve-mcp`: 「🎬 シネマ仕上げ＆EDL」タブおよび MCP `cinema_finishing_and_edl`（全 **74 MCP ツール**）を追加

## [4.0.0] - 2026-11-21

マスタースタジオ＆クリエイティブ物理マイルストーン v4.0（#33〜#36）をすべて実装し、全 36 ロードマップ項目を完全達成しました（Pure Rust / ゼロ `unsafe` / ゼロ追加依存・全 **70 MCP ツール**）。

### #33 プロ・シネマカラー管理（ACEScg / OpenColorIO v2 パイプライン＆カメラ Log IDT）
* `ve-core` / `ve-render`: `color_mgmt` モジュール — Rec.709 / ACEScg (AP1) / Display P3 / Rec.2020 の厳密 3×3 色空間変換行列、カメラ Log EOTF（Sony S-Log3・Panasonic V-Log・ARRI LogC3）、ACES 1.3 Reference Gamut Compression（ネオン色相破綻防止）、ACES Fitted / AgX Punchy / Reinhard Extended トーンマッパー、`.ocio` v2 設定 YAML 書き出し（`export_ocio_config_yaml`）、および `Scene::color_management` / `EditCommand::SetColorManagement` を `RenderGraph` 最終段へ統合
* `ve-app` / `ve-mcp`: v4.0 マスタースタジオ「🎨 ACEScg / OCIO」タブおよび MCP `aces_color_management` を追加

### #34 決定論的 2D リジッドボディ物理演算エンジン（自動キーフレームベイク）
* `ve-core`: `physics` モジュール — 60Hz 固定タイムステップの 2D 剛体物理エンジン（重力・床/壁バウンス・摩擦回転・剛体同士の弾性衝突インパルス・中心ボテックス引力）と 4 種プリセット（`BouncingTitle` / `DominoCascade` / `ZeroGravityFloat` / `OrbitalVortex`）、および `x`/`y`/`rotation_deg` への 1-Undo キーフレーム自動ベイク `build_physics_bake_commands` を実装
* `ve-app` / `ve-mcp`: 2D 軌跡リアルタイム可視化キャンバス付き「🏀 物理演算エンジン」タブおよび MCP `physics_simulate_and_bake` を追加

### #35 オフライン・プロシージャル生成スタジオ（動画背景ジェネレーター ＆ Foley/SFX シンセサイザー）
* `ve-core` / `ve-render`: `generative` / `generative_render` モジュール — `ItemKind::GenerativeBg`＆`EditCommand::SetGenerativeBg` による 6 種の決定論アニメーション背景（オーロラ・シネマ玉ボケ・サイバー 3D グリッド・リキッドマーブル・スターフィールドワープ・アブストラクト波）を `RenderGraph` へ統合
* `ve-audio`: `foley` モジュール — 6 種プロシージャル効果音（ウーッシュ遷移・重低音インパクト・UI ポップ・グリッチ電子音・環境雨音・テンションライザー）の 48kHz ステレオ PCM/WAV 合成（`synthesize_foley_sfx_pcm` / `write_stereo_wav_file`）を実装
* `ve-app` / `ve-mcp`: 「🌌 背景＆Foley SFX」タブおよび MCP `generative_bg_and_foley` を追加

### #36 放送コンプライアンス QC 監査 ＆ 高 CTR サムネイル抽出 ＆ 自己完結型 HTML5 レビュープレイヤー
* `ve-core` / `ve-render`: `broadcast_qc` モジュール — 4 規格プロファイル（YouTube 1080p / 放送 EBU R128 / Shorts 9:16 / シネマ 4K）での ITU-R BS.1770 True-Peak/LUFS・ITU-R BT.1702 光過敏フラッシュ検査・輝度ガマット QC 監査 `run_broadcast_qc_audit`、エッジ鮮鋭度＋彩度＋コントラスト評価による `1280×720` 高 CTR ヒーローサムネイル自動抽出 `select_best_thumbnail_frame`、およびサーバー不要・フレーム PNG Base64 埋込の単一ファイル HTML5 インタラクティブレビュープレイヤー書き出し `export_portable_web_review_html` を実装
* `ve-app` / `ve-mcp`: 「📡 放送QC＆HTML5レビュー」タブおよび MCP `broadcast_qc_and_web_export`（全 **70 MCP ツール**）を追加

## [3.0.0] - 2026-11-21

次世代ワールド＆GPU マイルストーン v3.0（#29〜#32）をすべて実装し、全 32 ロードマップ項目を完全達成しました（Pure Rust / ゼロ `unsafe` / ゼロ追加依存・全 **66 MCP ツール**）。

### #29 フル GPU コンピュートパイプライン（Vulkan / Metal / DX12 WGSL ＆ 4K スコープ）
* `ve-render`: `gpu_v30` モジュール — `@compute @workgroup_size(8, 8)` WGSL コンピュートシェーダー `COLOR_GRADE_COMPUTE_WGSL` および原子ヒストグラム／スコープ用 `VIDEO_SCOPES_COMPUTE_WGSL`（`atomicAdd`）を追加し、`naga` 静的検証・`wgpu` ヘッドレス GPU ディスパッチ（`GpuV30Pipeline`）・決定論的 CPU フォールバック（`run_gpu_or_cpu_grade_and_scopes`）・1080p/4K 実測ベンチマーク（`benchmark_v30_gpu_pipeline`）を実装
* `ve-app` / `ve-mcp`: v3.0 スタジオ「⚡ GPU コンピュート＆4K」タブおよび MCP `gpu_v30_pipeline` を追加

### #30 3D メッシュ / glTF 2.0 シーン合成 ＆ 3D カメラトラッカー
* `ve-core`: `scene3d` モジュール — Pure-Rust RFC 4648 `base64_decode`・glTF 2.0（`.gltf` JSON + embedded Base64 data URI / 外部 `.bin` ＆ `.glb` バイナリコンテナ）パーサ `parse_gltf_or_glb`・GLB エンコーダ `encode_mesh_to_glb`・プロシージャル 3D キューブ／球体／トーラス／**5×7 押し出し 3D 立体テキスト**・`ItemKind::Mesh3D`＆`EditCommand::SetMesh3D` を実装
* `ve-render`: `mesh3d_render` モジュール — Z バッファ付き PBR 3D ラスタライザ（GGX 鏡面・Schlick Fresnel・スタジオ環境反射・`Light3D` 連動・ワイヤーフレーム）を `RenderGraph` に統合し、特徴点視差＋Z ドリー復元の 3D カメラトラッカー `analyze_3d_camera_track`＆`build_3d_camera_track_command` を追加
* `ve-app` / `ve-mcp`: プレビュー直接操作ギズモ対応、「🧊 3D メッシュ/glTF ＆ カメラ追跡」タブ、および MCP `scene_3d_and_camera_track` を追加

### #31 オフライン多言語 AI 吹替 ＆ 音声リップシンク自動生成
* `ve-audio` / `ve-core`: `dubbing` モジュール — 完全オフライン（クラウド送信ゼロ）の日英テキスト→母音音素アライメント `align_text_to_phoneme_segments`・5 話者プリセットの 3 フォルマント共振 48kHz ステレオ音声合成 `synthesize_offline_dubbing_pcm`・字幕切替＋吹替 WAV 配置＋全立ち絵（`CharacterSprite`）への音素リップシンク一括同期 `build_dubbing_timeline_commands`（`EditCommand::SetItemPhonemes` 1-Undo 対応）を実装
* `ve-app` / `ve-mcp`: 「🎙 オフライン吹替＆リップシンク」タブ（母音タイムラインプレビュー付）および MCP `offline_ai_dubbing_lipsync` を追加

### #32 リアルタイム P2P / LAN ＆ CRDT 同時共同編集（クラウド不要ローカルチーム編集）
* `ve-core`: `crdt_sync` モジュール — Lamport 論理時計＋Vector Clock＋決定論的全順序 `(lamport, peer_id, op_id)` による可換・結合・冪等な Op-Based CRDT（`CrdtSyncLog`）・ライブピアカーソル在席管理（`PeerCursorState`）・トークン認証付き Pure-Rust LAN TCP JSON-Lines ピア同期サーバー＆クライアント（`LanCollabHost` / `sync_crdt_with_lan_peer`）・Delta JSON 入出力を実装
* `ve-mcp` / `ve-app`: `EditorSession::crdt_log` 共有統合、「🌐 P2P/CRDT 同時共同編集」タブ、および MCP `crdt_realtime_collab`（全 **66 MCP ツール**）を追加

## [2.1.0] - 2026-11-21

シネマ＆クリエイタースタジオ v2.1 マイルストーン（#25〜#28）をすべて実装し、全 28 ロードマップ項目を達成しました（Pure Rust / ゼロ `unsafe` / ゼロ追加依存・全 **62 MCP ツール**）。

### #25 プロ・カラーグレーディング完成（RGB/マスタートーンカーブ・HSL 二次色補正・ショット間自動カラーマッチ）
* `ve-core` / `ve-render`: `ColorCurves`（Master/R/G/B 制御点＋プリセット 3 種）および Fritsch-Carlson 単調 3 次エルミートスプライン補間 `evaluate_tone_curve_lut`（オーバーシュート無し）、`HslQualifier`＆`apply_hsl_qualifier_rgb`（特定色相・彩度・輝度のソフト抽出＋色相シフト/彩度/輝度補正＋非選択モノクロ暗転マット可視化）、および Reinhard 方式統計カラーマッチ `compute_auto_color_match` を `apply_scene_color_grade` へ統合
* `ve-app` / `ve-mcp`: シネマ＆クリエイタースタジオ「🎨 トーンカーブ / HSL / カラーマッチ」タブ（ドラッグ制御点＆スプライン描画キャンバス付）および MCP `pro_color_match_and_grade` を追加

### #26 自動 2D 手ぶれ補正 ＆ 平面 4 点コーナーピン合成（VFX トラッキング拡張）
* `ve-core` / `ve-render`: 8×8 部分ピボット付きガウス消去法による厳密 $3\times 3$ 射影ホモグラフィ `solve_unit_square_to_quad_homography`＆`apply_corner_pin`（エッジアンチエイリアスフェザー付・`EditCommand::SetCornerPin`）を `RenderGraph` に統合。さらに 4 象限マルチパッチカメラ運動推定 `estimate_global_frame_motion`・ゼロ位相平滑化手ぶれ補正 `analyze_camera_shake`・自動クロップ拡大＋1-Undo キーフレーム生成 `build_stabilize_commands` を実装
* `ve-app` / `ve-mcp`: 「📹 手ぶれ補正 / 4点コーナーピン」タブ（ブレ軌跡スパークライン＋ドラッグ操作可能な 4 隅射影クワッドキャンバス）および MCP `vfx_stabilize_and_corner_pin` を追加

### #27 3D 空間オーディオ（バイノーラルパンナー）＆ マスタリング DSP スイート
* `ve-audio` / `ve-core`: Woodworth 球面頭部モデルの ITD 両耳間時間差（端数サンプル補間）・ILD 両耳間レベル差・頭部回折シャドウ LPF・距離減衰・空間初期反射を備える `apply_binaural_spatial_3d`（`"spatial_3d"`）、位相滑らかな 3 バンド独立ダイナミクス `apply_multiband_compressor_3band`（`"multiband_comp"`）、および ITU-R BS.1770 準拠の 4× Catmull-Rom オーバーサンプリング True-Peak 計測 `measure_true_peak_dbtp`＆ブリックウォールリミッター `apply_true_peak_limiter`（`"true_peak_limiter"`、既定 `-1.0 dBTP` 厳守）を `apply_audio_effect_chain` に統合
* `ve-app` / `ve-mcp`: 「🎧 3D空間オーディオ / マスタリング」タブ（360° インタラクティブトップダウンレーダー＋True-Peak/LUFS 放送安全判定）および MCP `spatial_and_master_audio` を追加

### #28 ダイナミック・キネティック字幕 ＆ 多言語字幕ローカライズ切替
* `ve-core` / `ve-render`: `kinetic_sub` モジュール — 日本語・英語ハイブリッドのワード／文節トークナイザー `tokenize_kinetic_words`、4 種ハイライトモード（`WordPopColor` / `KaraokeSweep` / `ProgressiveReveal` / `KeywordPulse`）による毎フレーム動的 AviUtl2 `<#RRGGBB><sNN>` マークアップ生成 `generate_kinetic_inline_markup`（`RenderGraph` 統合・`EditCommand::SetKineticSubtitle`）、および多言語字幕テーブル抽出・スプレッドシート互換 CSV 入出力・1-Undo 言語一括切替（`extract_localization_table` / `export_localization_csv` / `import_localization_csv` / `build_apply_locale_commands`）を実装
* `ve-app` / `ve-mcp`: 「💬 キネティック字幕 / 多言語切替」タブ（ライブプレビューバー＆CSV エディタ付）および MCP `kinetic_subtitles_and_localize`（全 **62 MCP ツール**）を追加

## [2.0.0] - 2026-11-21

次世代 AI ＆ ノード合成・共同編集フロンティア v2.0 マイルストーン（#21〜#24）をすべて実装し、全 24 ロードマップ項目を完全達成しました（Pure Rust / ゼロ `unsafe` / ゼロ追加依存・3 ワークスペース・全 **58 MCP ツール**）。

### #21 ノードベース合成グラフ（第 3 ワークスペース：Fusion / Nuke スタイル）
* `ve-core`: `node_graph` モジュール（`NodeCompositeGraph`・11 種ノード：`LayerInput` / `SolidColor` / `Effect` / `ChannelSplit`［RGB/Alpha/Luma/3D Depth］/ `ChannelMerge` / `Transform` / `Merge`［`mask` 入力対応］/ `MaskCombine` / `ColorCorrect` / `DepthFog` / `Output`、Kahn トポロジカルソート＆サイクル検出、自動整列、双方向変換 `from_scene_layers` ＆ `sync_node_graph_to_scene_layers`、`EditCommand::SetNodeGraph`）を追加
* `ve-render`: `node_eval::evaluate_node_composite_graph` を `RenderGraph` に統合し、ノードグラフ有効時に 3D 深度パケット付きトポロジカル評価を実行
* `ve-app` / `ve-mcp`: 第 3 ワークスペース `WorkspaceMode::NodeComposite`＆インタラクティブノードキャンバス `Pane::NodeGraph`（ドラッグ配置・ベジェ配線・バイパス・ズーム/パン・双方向同期）および MCP `manage_node_graph` を追加

### #22 ローカル AI セグメンテーション ＆ インテリジェント自動リフレーム
* `ve-render`: 完全オフライン（クラウド送信ゼロ）の `ai_vision` モジュールを実装 — ローカル推論ステータス検出（Pure-Rust 内蔵＋オプショナル `models/*.onnx` / `VE_LOCAL_ONNX_BIN`）、グリーンバック不要人物切り抜き `apply_ai_segmentation`（`ai_segment` エフェクト統合）、顔・肌色＋動き＋エッジ顕著性＋ゼロ位相平滑化の `analyze_scene_auto_reframe`＆`build_auto_reframe_commands`、Lanczos-3＋エッジ誘導ローカル超解像（`upscale_super_resolution` / `ai_super_res`）、双方向オクルージョン保護オプティカルフロー補間（`estimate_optical_flow` / `interpolate_frame_optical_flow`）を `RenderGraph` の `PlaybackSettings::optical_flow_interp` へ統合
* `ve-app` / `ve-mcp`: フロンティアスタジオ「🧠 ローカル AI ビジョン」タブ（被写体軌跡グラフ付き）および MCP `run_local_ai_vision` を追加

### #23 マルチエージェント AI 編集ディレクター（MCP オーケストレーション ＆ 編集レシピ）
* `ve-core`: `recipe` モジュール（`EditRecipe`・5 専門ロール `AgentRole`・`VisualCheckExpectation`・Pure-Rust YAML/JSON シリアライザ＆パーサ・`{{var}}` 変数展開・履歴マクロ自動記録 `record_recipe_from_commands`・標準ディレクターレシピ 3 種・`ProjectFolder::recipes_dir()` CRUD）を追加
* `ve-mcp` / `ve-app`: `director` オーケストレータ（人間承認ゲート `AwaitingApproval`・`render_frame_preview` 相当の自動視覚自己検査 `inspect_preview_frame_metrics`・Undo ロールバック対応）、MCP `orchestrate_edit_recipe`（全 **58 MCP ツール**）、およびフロンティアスタジオ「🤖 AI 編集ディレクター」UI を追加

### #24 共同編集・差分マージ ＆ タイムコードレビュー（Git-Friendly NLE）
* `ve-core`: `collab` モジュール（意味的タイムライン差分 `diff_projects`・3-Way 意味的ブランチマージ `merge_projects_three_way`［非競合自動統合＋競合解決 `KeepOurs`/`KeepTheirs`/`KeepBothDuplicate`＋1 ステップ Undo 可能な `ReplaceProjectSnapshot`］・Frame.io CSV/JSON＆YouTube タイムスタンプレビューコメント入出力・ステータス別カラー付きマーカー自動変換・`ProjectFolder::snapshots_dir()` CRUD）を追加
* `ve-app` / `ve-mcp`: フロンティアスタジオ「🤝 共同編集・Diff＆レビュー」UI（カラー付き Diff・クリックシーク・3-Way 競合解決・Frame.io/YouTube 入出力）および MCP `collab_diff_and_review` を追加

## [1.0.0] - 2026-11-21

長尺・大規模・プロ品質のプロダクション完成版マイルストーン v1.0（#17〜#20）をすべて実装しました（Pure Rust / ゼロ `unsafe` / ゼロ追加依存・全 **54 MCP ツール**）。

### #17 マルチカメラ編集 ＆ 音声相互相関による自動同期
* `ve-audio`: 2 段階正規化相互相関（500Hz RMS エンベロープ粗探索 → 8kHz 波形精密探索、`estimate_audio_offset_xcorr`）によるサブフレーム精度（0.125ms）の自動同期オフセット算出を実装
* `ve-core` / `ve-app` / `ve-mcp`: マルチカム自動整列（`build_multicam_sync_align_commands`）・2×2 / 3×3 同時プレビューグリッド＆数字キー `1`〜`9` ライブスイッチング記録・1 ステップ Undo 切替カット確定（`build_multicam_switch_cut_commands`）および MCP `sync_multicam` を追加

### #18 パフォーマンス革命：HW デコード ＆ 並列合成 ＆ 永続ディスクキャッシュ
* `ve-media`: FFmpeg ハードウェアデコード（`d3d11va` / `dxva2` / `vaapi` / `videotoolbox`）自動検出＆安全 Software フォールバック（`open_video_stream_with_hwaccel`）および解像度・コーデック可変プロキシ生成（`ProxyProfile` / `H264Fast` / `MjpegIntra`）を実装
* `ve-render`: マルチスレッド並列フレームバッチレンダリング（`render_frame_batch_parallel`）と `@compute @workgroup_size(8, 8)` `wgpu` コンピュートシェーダーコンポジタ（`WgpuComputeCompositor` / `composite_compute.wgsl`）を実装
* `ve-core` / `ve-app`: アプリ再起動後も再利用できる SSD 永続フレームキャッシュ（`PersistentFrameCache` / `cache/frames/` コンテンツハッシュ＋LRU 管理）を `RenderGraph` / `RamPreviewManager` へ統合し、バックグラウンド書き出しも並列化

### #19 ノンリニア編集プロ機能 ＆ 音声ポストプロダクション完成
* `ve-core` / `ve-app`: スリップ／ロール／スライドトリム（`SlipTrim` / `RollTrim` / `SlideTrim`）、クリップグルーピング＆A/V リンク解除（`Ctrl+G` / `Ctrl+Shift+G` / `SetGroupId`）、タイムライン上のボリューム（黄）・パン（シアン）オートメーションカーブ直接描画、トラックミキサー（`SetLayerMixer`：フェーダー/パン/ソロ/ミュート/バス/Aux リバーブセンド）、マイク直接アフレコ録音（`VoiceoverRecorder`）を実装
* `ve-audio`: Pure-Rust Hann 窓 STFT スペクトル減算ノイズリダクション（`noise_reduction`）、ダイナミック LPF ディエッサー（`de_esser`）、オフライン Mid/Side＋帯域ボーカル／BGM 分離（`separate_vocal_bgm_stems`）を追加
* `ve-core` / `ve-media` / `ve-mcp`: 書き出し前検証チェックリスト（`validate_project_delivery`）、Pure-Rust IEEE CRC-32 ZIP アーカイブパッケージ化（`archive_project_to_zip`）、Rec.709 SDR カラータグ＆HDR10 PQ 10-bit（BT.2020 / ST 2084 / `yuv420p10le`）書き出し、および MCP `nle_pro_edit` / `validate_and_package_project` を追加

### #20 v1.0 品質保証・カスタマイズ・配布エコシステム
* `ve-core` / `ve-app` / `ve-mcp`: カスタムキーバインド（AviUtl2 / Premiere Pro / DaVinci Resolve / After Effects プリセット＆JSON 入出力）、多言語 UI（日本語 / 英語 `tr`）、UI テーマ 4 種＆フォント倍率アクセシビリティ、FIPS 180-4 Pure-Rust SHA-256 署名検証＆サンドボックス権限明示付き公式拡張レジストリブラウザ、および MCP `manage_ecosystem` を追加（全 **54 MCP ツール**）
* 配布＆QA: Windows `winget` マニフェスト（`packaging/winget/0tsu-0w0.VideoEditingApp.yaml`）・macOS Universal `.app` Bundle・Linux AppDir（`packaging/linux/ve-app.desktop`）対応 `.github/workflows/release.yml`、およびゴールデン視覚回帰テストスイート（`crates/render/tests/visual_regression.rs`）を追加

## [0.9.0] - 2026-11-21

AE 級プロシージャル演出・テンプレート量産・高度な 2D/3D 合成を実現する v0.9 ロードマップ（#14〜#16）をすべて実装しました。

### #14 Pure-Rust エクスプレッションエンジン（式アニメーション）
* `ve-core`: ゼロ `unsafe`・決定論的サンドボックス式パーサ＆バイトコード VM（`expression` モジュール：`time`, `local_time`, `duration`, `progress`, `fps`, `frame`, `value`, `wiggle(freq, amp[, octaves])`, `noise`, `random`, `sin`/`cos`/`pow`/`clamp`/`linear`/`ease`, `loopOut("cycle"|"pingpong"|"offset"|"continue")`, `audio_band("low"|"mid"|"high"|"rms")`, `layer("名前").prop`）およびキーフレーム焼き込み `build_bake_expression_command`、`EditCommand::SetExpression` を実装
* `ve-render`: `RenderGraph` の全アイテム変形・トリムパス評価へエクスプレッションを統合（`audio_band` 遅延算出付き）
* `ve-app` / `ve-mcp`: インスペクタの式エディタ（リアルタイム評価値＆構文エラー表示・スニペット・Bake ボタン）、グラフエディタの式カーブ可視化、および MCP ツール `set_expression` を追加

### #15 モーショングラフィックス テンプレート（`.mogrt` 相当）＆ プロジェクトテンプレート
* `ve-core`: `MotionTemplate` / `TemplateBinding` / `ProjectTemplate`、イントロ・アウトロ尺を保護し中間のみ伸縮するレスポンシブ時間伸縮 `apply_responsive_time_stretch`、組み込みモーショングラフィックス 3 種（ニュース風ローワーサード / キネティック OP タイトル / 告知 CTA カード）＆プロジェクト雛形 3 種、`ProjectFolder` の `templates/`・`templates/projects/` 永続化 CRUD、`EditCommand::UpdateTemplateInstance` を実装
* `ve-app` / `ve-mcp`: テンプレートギャラリー、選択時に公開パラメータだけを表示する専用編集カード、現シーン保存・プロジェクト雛形新規作成 UI、および MCP ツール `manage_templates` を追加

### #16 高度な 2D/3D 合成：パーティクル・自由ベクターシェイプ・3D ライト＆モーションブラー
* `ve-core` / `ve-render`: 決定論的シード 2D/3D パーティクルエミッター `ItemKind::ParticleEmitter`（紙吹雪・雪・火花・光粒・集中線・スピードライン）、自由ベジェベクターシェイプ `ItemKind::VectorShape`（単色/線形グラデーション塗り・破線ストローク・トリムパスアニメーション）、3D カメラ空間のディレクショナル／ポイントライト＆ドロップシャドウキャッチャー（`Light3D`）、およびシャッター角度ベース サブフレーム合成モーションブラー（プレビュー軽量 / 書き出し高品質切替 `MotionBlurConfig`）を実装
* `ve-app` / `ve-mcp`: タイムライン「＋ パーティクル」「＋ ベクター」ボタン、専用インスペクタ、3D ライト＆モーションブラー UI、`add_object` 拡張および MCP ツール `set_scene_motion_blur` を追加（全 **50 MCP ツール**）

## [0.8.0] - 2026-11-21

爆速カット・音ハメ編集・プロ級カラーグレーディングを統合する v0.8 ロードマップ（#11〜#13）をすべて実装しました。

### #11 テキストベース編集（文字起こし連動リップルカット ＆ フィラー自動除去）
* `ve-core`: `text_edit` モジュールを追加（`extract_transcript_entries`・日本語/英語フィラー検出 `analyze_fillers`・語句掃除 `build_strip_filler_words_commands`・連動レイヤー一括リップルカット `build_text_based_delete_commands`・隣接区間スワップ並べ替え `build_text_based_reorder_commands`、すべて 1 ステップ Undo 対応）
* `ve-app`: `AudioAi3DPanel` に「9. テキストベース編集」パネルを追加（クリックシーク、複数選択一括カット、⬆/⬇ 区間入替、フィラー一括カット＆セリフ内語句掃除）
* `ve-mcp`: MCP ツール `text_based_edit` を追加

### #12 BGM ビート自動検出 ＆ ビートスナップ編集
* `ve-audio`: Pure-Rust オンセット包絡＋自己相関 BPM 推定＋位相アライメント（`detect_audio_beats` / `detect_beats_from_waveform`）を実装
* `ve-core`: ビート自動カット（`build_beat_cut_commands`）・最寄りビート整列（`build_snap_to_beats_commands`）・小節/全拍マーカー配置（`build_beat_markers_command`）を実装
* `ve-app` / `ve-mcp`: タイムライン「🥁 ビート検出」バー・ビートグリッド縦線描画（小節頭ゴールド / 拍シアン）・ドラッグ/トリムのビート自動吸着、および MCP ツール `detect_beats` を追加

### #13 `.cube` 3D LUT 対応 ＆ 3-Way カラーグレーディング ＆ リアルタイムビデオスコープ
* `ve-core`: 非破壊 `SceneColorGrade`（露出・コントラスト・彩度・色温度・ティント・3-Way Lift/Gamma/Gain・`.cube` LUT パス/強度）と `EditCommand::SetSceneColorGrade`、`ProjectFolder::luts_dir()` を追加
* `ve-render`: Adobe / DaVinci 標準 `.cube` 3D LUT パーサ＆四面体補間 `CubeLut3D::sample_tetrahedral`、組み込みシネマルック 3 種＋サンプル `.cube` 生成 `emit_sample_cube_luts`、`RenderGraph` 最終段への統合（プレビュー／RAM／書き出し／MCP 完全一致）、および高速ビデオスコープ解析 `compute_video_scopes`（Waveform / RGB Parade / Vectorscope / RGBY Histogram）を実装
* `ve-app` / `ve-mcp`: ドラッグ操作可能な 3-Way カラーホイール＆`.cube` ピッカー UI、プレビュー連動リアルタイム 4 分割ビデオスコープパネル、および MCP ツール `set_color_grade` を追加（全 47 MCP ツール）

## [0.7.1] - 2026-11-21

v0.3〜v0.4 の残課題（プリセット管理・専用インスペクタ・ショートカット・マーカー編集・UI 残骸整理・ドキュメント最新化）をすべて補完しました。

### 字幕スタイル＆エフェクトチェーン プリセット管理（`presets/*.json`）＋ 影色・座布団色 RGBA ピッカー
* `ve-core`: `TextStylePreset`（4 種の標準 YouTube/ゆっくり/シネマプリセット）と `EffectPreset::default_presets()`（3 種の標準エフェクトチェーン）を追加し、`ProjectFolder` に `presets/text_styles/*.json`・`presets/effects/*.json` の安全な保存・読込・削除（パストラバーサル防止）を実装
* `ve-app`: 字幕装飾インスペクタへ影色（`shadow_color`）・座布団色（`box_color`）の RGBA カラーピッカーおよび 1 クリックプリセット適用・保存・削除 UI を追加。映像エフェクト欄へエフェクトチェーンプリセット保存・適用・削除 UI を追加
* `ve-mcp`: MCP ツール `manage_presets`（`list` / `apply_text_style` / `apply_effect_preset` / `save_text_style` / `save_effect_preset`）を追加（全 44 ツール）

### フィルタオブジェクト・グループ制御・オーディオスペクトラム専用インスペクタ
* `ve-core`: Undo 対応コマンド `EditCommand::SetFilterObject` / `SetGroupControl` / `SetAudioSpectrum` を追加
* `ve-app`: `ItemKind::FilterObject`（組み込み＋プラグイン種別・適用レイヤー範囲・パラメータ）、`ItemKind::GroupControl`（対象レイヤー数）、`ItemKind::AudioSpectrum`（連動音声レイヤー・サイズ・バー本数・感度・基本色/ピーク色）の専用編集 UI をインスペクタへ統合

### タイムライン操作ショートカット補完 ＆ マーカー編集 UI
* `ve-core` / `ve-mcp`: `EditCommand::UpdateMarker` および MCP `manage_markers` の `update` アクション（ラベル・`color_hex` 更新）を追加
* `ve-app`: タイムラインへ `Ctrl+C`（コピー）、`Ctrl+V`（再生ヘッド位置へ相対オフセット維持で貼り付け）、`Ctrl+D`（複製）、`Ctrl+A`（全選択）、`Backspace`（削除 / `Shift+Backspace` リップル削除）、`Home`/`End`（先頭・末尾ジャンプ）を追加。ルーラー上のマーカークリックでラベル＆5 色パレットをその場で編集可能に拡張

### UI 残骸クリーンアップ ＆ ドキュメント最新化
* `ve-app`: 旧 Phase 1a / Phase 2 の仮文言（`"Phase 2 Hybrid Motion Project"`、`"日本語IME PoC 検証 (Phase 1a)"` および未使用 1 行テスト欄）を本番向けの簡潔な字幕エディタ＋折りたたみ IME 診断ログへ整理
* `README.md`: v0.7.1 現在の全機能・44 MCP ツール・WASM プラグイン・GitHub Releases ビルド情報へ最新化

## [0.7.0] - 2026-11-21

上級映像表現＆エコシステム拡張の v0.7 ロードマップ（#8〜#10）を全実装し、全 10 項目のロードマップを 100% 完了しました。

### #8 自由ベジェマスク ＆ 自動モーショントラッキング（顔モザイク・テロップ追従）
* `ve-core` / `ve-render`: 3次ベジェ閉曲線マスク `BezierMask`（楕円/矩形/ひし形プリセット・加算/減算・反転・2パス分離フェザー・`EditCommand::SetMasks` 1ステップ Undo 対応）とスキャンラインラスタライザ `apply_bezier_masks` を実装
* `ve-app`: プレビューキャンバス上でのベジェマスク輪郭描画および頂点・接線ハンドルの直接ドラッグ編集、インスペクタ編集 UI を追加
* `ve-render` / `ve-core`: Pure-Rust 1ポイント自動モーショントラッカー `track_point_in_scene`（粗→密テンプレートマッチング＋サブピクセル補間）と、結果を標準 `x`/`y` キーフレームへ焼き込む `build_motion_track_keyframes_command` を実装
* `ve-mcp`: MCP ツール `set_bezier_mask` を追加

### #9 WASM（WebAssembly）動的プラグインロード
* `ve-plugin-api`: Pure-Rust・ゼロ `unsafe`・ゼロ追加依存の WebAssembly 1.0 サンドボックス VM（`WasmModule` / `WasmInstance`：ホストインポート禁止・4MiB メモリ境界検証・命令フューエル上限保護）を実装
* `ve-plugin-api`: `plugins/*.wasm` の動的ロード・自動ホットリロード・破損時ロールバックを担う `WasmPluginManager` と、実行可能な実 `.wasm` サンプル 3 種生成（`emit_sample_wasm_plugins`）を実装
* `ve-app` / `ve-mcp`: 500ms ホットリロード監視、インスペクタ WASM プラグイン管理 UI、バックグラウンド書き出し時の自動ロード、MCP ツール `list_or_reload_wasm_plugins` を追加

### #10 AI ハイライト自動抽出 ＆ ショート動画自動切り抜き
* `ve-core`: 音声エネルギーピーク・発話/字幕密度・強調キーワード・マーカーを複合スコアリングして非重複（NMS）抽出する `extract_highlight_candidates` を実装
* `ve-core`: 抽出候補から **1080×1920（9:16）ショート動画シーン** を自動トリム（`source_offset`/キーフレーム補正）＆セーフゾーン 13 文字改行リレイアウトする `build_shorts_clip_scene_command`（`EditCommand::CreateScene` 1ステップ Undo）を実装
* `ve-app` / `ve-mcp`: `AudioAi3DPanel` のハイライト抽出＆1クリック 9:16 ショート生成 UI および MCP ツール `extract_highlights` を追加

## [0.6.0] - 2026-11-21

解説・実況・ショート動画の量産性を飛躍させる v0.6 ロードマップ（#4〜#7）をすべて実装しました。

### #4 BGM 自動ダッキング（サイドチェイン音量減衰）＆ オーディオリアクティブ
* `ve-audio`: 発話レイヤー（サイドチェイン）のエンベロープに応じて BGM レイヤーを滑らかに自動減衰する `apply_sidechain_ducking` を `AudioGraph` へ統合（プレビュー再生＆書き出し完全一致）
* `ve-audio`: Pure-Rust Hann 窓付き Goertzel 対数帯域スペクトラム解析 `analyze_spectrum_bands`（Low / Mid / High / RMS）を実装
* `ve-core` / `ve-render`: `ItemKind::AudioSpectrum`（音声連動リアルタイムスペクトラム描画）と `AudioReactiveConfig`（帯域エネルギー連動の拡大率・Yバウンス・不透明度アニメーション）、`EditCommand::SetAudioDucking` / `SetAudioReactive` を実装
* `ve-app` / `ve-mcp`: インスペクタの BGM ダッキング＆オーディオリアクティブ設定 UI、タイムライン「＋ スペクトラム」配置（Transform Gizmo 操作対応）、MCP ツール `set_audio_ducking` を追加

### #5 台本（Markdown / CSV）→ タイムライン一括自動生成（ゆっくり・解説動画量産モード）
* `ve-core`: `parse_script_csv` / `parse_script_markdown` / `parse_script_auto` と、話者別自動配色・日本語自動改行・座布団字幕・ポーズ間調整を 1 ステップ Undo で組み立てる `build_script_timeline_commands` を実装
* `ve-app` / `ve-mcp`: `AudioAi3DPanel` の台本一括生成 UI（`.csv` / `.md` 読込、背景画像同時配置、任意でローカル TTS 実尺連携）および MCP ツール `import_script` を追加

### #6 SRT / ASS 字幕入出力 ＆ 他ソフト互換（AviUtl `.exo` / OpenTimelineIO）
* `ve-core`: Pure-Rust の SRT / ASS (v4+) 字幕インポート＆エクスポート、AviUtl `.exo` パーサ（UTF-16LE 16進 `text=` 日本語復号＋座標・色・拡大率・透明度・回転対応）、および OpenTimelineIO `.otio` JSON エクスポートを実装
* `ve-app` / `ve-mcp`: `AudioAi3DPanel` の字幕・互換入出力 UI および MCP ツール `import_subtitles_or_exo` / `export_subtitles_or_otio` を追加

### #7 レンダーキュー（バッチ連続書き出し）
* `ve-app`: マルチジョブ連続書き出しマネージャー `RenderQueueState` を実装（MP4 H.264 / 9:16 縦動画自動リフレーム MP4 / H.265 / WebM Alpha / WAV / SRT / ASS / OTIO、1 クリック「YouTube 一括セット追加」、並び替え・削除、順次バックグラウンド書き出し＆進捗表示・キャンセル対応）

## [0.5.0] - 2026-11-21

プレビュー直感操作・動画デコード高速化＆RAM先読み・縦動画プリセット／OSネイティブファイル選択／自動保存を実装しました。

### #1 プレビュー画面上の直接操作（Transform Gizmo ＆ ガイド線）
* `PreviewCanvasState`: プレビュー上の直接クリック選択、バウンディングボックス・4隅スケールハンドル（`Shift` で比率維持）・回転ハンドル（`Shift` で 15° スナップ）・中央＆セーフマージン吸着ガイド線・3分割グリッド・9:16 Shorts/TikTok UI 被り警告エリア・ホイールズーム＆中ドラッグパンを実装（すべて `EditCommand::SetTransform` Coalescing 1ステップ Undo 対応）
* `ve-render`: `Transform2D::rotation_deg` の線形空間バイリニア回転描画と `render_project_scene_scaled`（シーン座標とプレビュー描画の 1:1 一致）を実装

### #2 動画デコード高速化 ＆ RAM プレビュー（バックグラウンド先読みキャッシュ）
* `ve-media` / `ve-render`: 常駐 FFmpeg パイプによる連続フレームデコーダ `VideoStreamDecoder` を `RenderGraph` へ統合し、毎フレームプロセス起動を排除
* `ve-app`: 専用ワーカースレッド先読みキャッシュ `RamPreviewManager`（最大 96 フレーム LRU・リビジョン更新時自動破棄）と、タイムラインルーラー下への AE 風緑色キャッシュ済みバー描画を実装

### #3 シーン設定 UI（1080p / 4K / 9:16 縦動画）・OS ネイティブファイル選択・自動保存
* `ve-core` / `ve-mcp`: `ScenePreset`（720p / 1080p / 4K / 9:16 Shorts / 1:1 Square）および `EditCommand::SetSceneSettings`（自動リフレーム＋Undo 対応）、MCP ツール `set_scene_settings` を追加
* `ve-app`: シーン設定モーダルと `WgpuPreviewPipeline` の解像度動的リサイズ、ゼロ依存 OS ネイティブファイル／フォルダ選択ダイアログ（Windows PowerShell WinForms / Linux `zenity`・`kdialog`）、および `backups/` ローテーション付き定期自動保存＆復元メニューを実装

## [0.4.0] - 2026-11-21

ロードマップ残バックログ（#3・#5・#6・#7・#8）をすべて実装完了しました。

### #3 無音区間自動カット（ジェットカット / Jump Cut）
* `ve-core` に RMS 発話区間検出（`detect_speech_intervals_from_rms`）および連動レイヤー一括カット＆左詰めコマンド生成（`build_jump_cut_commands`・1 ステップ Undo 対応）を追加
* タイムラインに「⚡ 無音カット」設定バー（解析レイヤー・RMS 閾値・最小無音長・語頭/語尾余白・連動レイヤー選択）を追加し、実メディア `AudioGraph` と `WaveformPeaks` の双方に対応
* 内蔵 MCP ツール `auto_jump_cut` を追加

### #5 カスタム WGSL シェーダー＆エフェクトの `wgpu` GPU オフロード
* `WgpuPreviewPipeline` に `Rgba16Float` Ping-Pong テクスチャ 2 枚と共通 48-byte `GpuEffectUniform`（`params[8]`, `resolution`, `time_sec`）を追加し、組み込み色調補正・2-Pass 分離ブラー・グロー・クリッピングおよびホットリロード済みカスタム WGSL パイプラインを GPU 実行
* ホットリロード成功時に `wgpu::RenderPipeline` を自動再構築し、検証エラー時は直前の正常パイプラインを保持
* オフスクリーン書き出し向け `HeadlessGpuOffloader` を実装（GPU 非搭載環境では CPU `RenderGraph` へ自動フォールバック）

### #6 Claude 字幕文脈補正 UI（差分確認）＆ MCP ワークフロー強化
* `AudioAi3DPanel` に「✨ Claude で字幕を文脈補正」（`CloudUploadGuard` 付き）およびオフライン「📝 自動改行プレビュー」と Before / After 差分確認・個別編集・1 ステップ Undo 一括適用 UI を追加
* インスペクタに「📋 MCPクライアント設定JSONをコピー」ボタンを追加
* 内蔵 MCP に `auto_jump_cut`, `refine_subtitles`, `import_media`, `manage_markers`, `start_export`（確認ガード＆出力名サニタイズ付き）を追加

### #7 キーボードショートカット完全化＆タイムライン操作性向上
* `Space`（再生/一時停止）、`←`/`→`（`Shift` で 10 フレーム移動）、`J`/`K`/`L` シャトル再生（`-4x/-2x/-1x/0/1x/2x/4x`、`AudioMasterClock` ロックフリー原子レート対応）
* `Ctrl + マウスホイール` による再生ヘッド中心のタイムラインズーム
* `M` タイムラインマーカー追加（ラベル・色付き、ルーラー旗クリックでジャンプ／右クリック削除、YouTube チャプターテキスト一括コピー）
* 空トラックドラッグによるラバーバンド矩形選択、複数選択クリップ同時ドラッグ移動、リップル削除（`Shift+Delete`）

### #8 GitHub Releases 自動配布パイプライン
* `.github/workflows/release.yml` を追加し、`v*` タグプッシュ時に Windows 11 x64（`.zip`）および Ubuntu Linux x64（`.tar.gz`）の最適化リリースバイナリと SHA-256 チェックサムを自動公開

## [0.3.0] - 2026-11-21

* AviUtl2 本体実用機能（A-1〜A-6: 名前付きカラーパレット、インライン制御文字＆補完、レイヤー常駐設定、シーンチェンジ、再生速度・逆再生・ループ、実務頻出フィルタ）
* 人気プラグイン相当機能（B-1〜B-7: 整列・隙間詰め・ミニマップ、フォント視覚化ピッカー、音声 DSP＆LUFS 正規化、エイリアス棚、テキスト検索・一括置換、かんしくん風フォルダ監視、演出プリセット）
* 字幕リッチ装飾（縁取り・ドロップシャドウ・座布団背景）

## [0.2.0] - 2026-11-21

* コードレビュー最適化・セキュリティ強化（PR #5）
* 実メディア動画・画像・PSD の本格描画＆軽量プロキシ自動生成＆バックグラウンド非同期書き出し（PR #6）

## [0.1.0] - 2026-11-21

仕様書 v1.1（[docs/spec.md](docs/spec.md)）の全ロードマップ（Phase 1a 〜 Phase 4）を実装しました。

### Phase 1a — コアエンジン PoC
* 有理数タイムベース `RationalTime`（705,600,000 ticks/sec）および 1フォルダ管理（`project.json` 原子的保存・`history.jsonl`・アセット参照＆プロジェクト収集）
* FFmpeg / FFprobe 外部 CLI サイドカーによるプローブ・デコード・書き出しと `symphonia` 音声デコード
* プレビュー／書き出し共通 `AudioGraph`・`AudioMasterClock`（A/V同期）・Windows `cpal` 出力
* Linear sRGB（`Rgba16Float`）+ Premultiplied Alpha 合成、`cosmic-text`+`swash` 日本語テキスト描画、`wgpu` プレビューパイプライン、`egui` 日本語 IME PoC パネル

### Phase 1b — 実用 NLE 土台と AI 接続
* `CommandBus`（GUI/MCP 共通実行・Undo/Redo・Command Coalescing・GUI ドラッグ排他ロック・`history.jsonl` クラッシュ復旧）
* AviUtl2 風インタラクティブタイムライン（ドラッグ移動・右端トリム・スナップ・分割・複数選択・音声波形描画）およびオフラインアセット再リンク UI
* 内蔵 MCP サーバー（ローカル Streamable HTTP `127.0.0.1` + 起動時ベアラートークン認証、`render_frame_preview`・`batch_execute` 等）
* GitHub Actions CI（Ubuntu `fmt`/`clippy`/テスト + Windows 11 x64 ビルド＆テスト）

### Phase 2 — AE 融合とワンクリック結合
* AviUtl2 中間点／AE キーフレーム統一モデルと 3次ベジェ曲線（値グラフ／速度グラフ＆ドラッグ可能なベジェハンドル）
* 2空間 UI 切替（メイン編集空間／モーション合成空間）および Smart Precompose（ワンクリック結合・ダブルクリック非破壊再編集・コンテンツハッシュ＆LRU キャッシュ管理）
* グループ制御・トラックマット（Alpha/Luma＋反転）・ブレンドモード・文字ごとアニメーター・基本 WGSL エフェクトチェーン（ブラー／グロー／色調補正／クリッピング）・透過書き出し（WebM VP9+Alpha / PNG 連番）

### Phase 3 — 音声自動化・立ち絵・3D
* 自動文字起こし3モード（ローカル Whisper/VAD・Gemini API・Claude API 文脈補正）、OS 資格情報ストア（Windows Credential Manager 等）、送信前コスト＆尺確認ガード
* 合成音声（TTS）ファイルペア自動取込（`.wav`+`.txt`+`.lab`）および VOICEVOX / COEIROINK / A.I.VOICE ローカル API 連携
* PNG 差分立ち絵の自動口パク（音量 RMS 連動／母音音素連動・設定レス音声レイヤー選択）
* 3D カメラ制御（位置・注視点・FOV・被写界深度ボケ・3D 空間配置・Z ソート合成）

### Phase 4 — 拡張性・OSS 化
* PSD ネイティブ立ち絵対応（`psd` による非表示差分レイヤー含む直接合成・自動目パチ・口パク連動）
* カスタム WGSL シェーダーのホットリロード（`naga` 静的検証＋エラー時フォールバック保護）
* 公開プラグイン API クレート `ve-plugin-api`（`PluginManifest` / `EffectPlugin` / `TimelineGeneratorPlugin` / `PluginRegistry` + リファレンス実装ビネット＆セピアプラグイン）
* MIT / Apache-2.0 デュアルライセンス、アーキテクチャ設計書、プラグイン開発ガイド、E2E 統合テスト基盤
