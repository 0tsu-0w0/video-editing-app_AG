# アーキテクチャ設計書 (`video-editing-app_AG` — v20.0.0)

## 1. ワークスペース依存関係（8 クレート・Pure Rust・ゼロ `unsafe`）

すべての機能を疎結合な **8 つの Rust クレート** に分離し、コアエンジン・プラグイン API・レンダラー・MCP サーバー・GUI を独立してテスト・再利用できる構成としています。

```mermaid
flowchart TD
    app["ve-app (eframe / egui_dock / Tri-Workspace + 6 Studio Hubs + v20.0 Relight/4DGS/AcousticRay/QA)"]
    mcp["ve-mcp (内蔵 MCP: Streamable HTTP / 20 ドメイン・全 144 ツール)"]
    render["ve-render (wgpu / Linear f16 / 18 WGSL Compute / Relight・4DGS・AcousticRay・QA / Regression Gate)"]
    ai["ve-ai (Whisper / Gemini / Claude / TTS / Keyring)"]
    audio["ve-audio (AudioGraph / Dolby Atmos ADM BWF・Binaural HRTF / 8-Band FFT EQ / Phase Vocoder / 修復)"]
    media["ve-media (FFmpeg CLI / HW Decode / HDR10 / RTMP・SRT / Symphonia)"]
    plugin["ve-plugin-api (公開 Plugin API + Pure-Rust WASM 1.0 VM v2: FX/AudioDSP/Transition/UI/SemVer/SHA-256)"]
    core["ve-core (RationalTime / Project / Arc Undo / FastBin / v12〜v20 Relight・4DGS・AcousticRay・QA)"]

    app --> mcp
    app --> render
    app --> ai
    app --> audio
    app --> media
    app --> plugin
    app --> core

    mcp --> render
    mcp --> ai
    mcp --> plugin
    mcp --> core

    render --> audio
    render --> plugin
    render --> core

    ai --> media
    ai --> core

    audio --> media
    audio --> core

    media --> core
    plugin --> core
```

### 大規模モジュールの責務分割（v10.0〜v20.0）
* `crates/core/src/command/` — `mod.rs`（`EditCommand` / `Arc<Project>` 共有 `CommandBus`）・`apply.rs`（決定論コマンド適用器）・`tests.rs`
* `crates/core/src/perf_engine.rs` — ゼロコピー GPU DAG プランナー・適応解像度 EMA＆スマート事前レンダリング・FastBin SHA-256 スナップショット＆メモリ監査・プロファイラ統計＆自動ボトルネック診断
* `crates/core/src/v120_studio.rs` — ST 2084 PQ/HLG HDR＆Dolby Vision XML・Power Window/6×6 Color Warper/Kodak 2383 フィルムプリント・RBJ 8-Band EQ/Phase Vocoder/AAF マニフェスト・日本語縦書きルビ/JIS 禁則/幾何学リピーター
* `crates/core/src/v130_cinema3d.rs` — glTF 2.0/VRM 4-Bone LBS スキニング＆モーフ表情・3D ボリューメトリック＆ビジュアル WGSL AST コンパイラ・Sutherland-Hodgman 凸多角形 Voronoi 破砕＆流体連成物理・Pure-Rust OpenEXR 2.0 互換 16-bit Half-Float Multi-Channel＆3D リライティング
* `crates/core/src/v140_ecosystem.rs` — マルチプロジェクト・ブランドデザインシステム＆フォルダ一括同期・ローカル編集スタイル統計学習＆タイムラインクエリ DSL・v0.1〜v14.0 スキーママイグレーション保証・WCAG 2.1 AAA 監査/自動修正・Viénot/Brettel 色覚多様性行列・WAI-ARIA メタデータ出力
* `crates/core/src/v150_hyperreal.rs` — GPU プレビュー直結スワップチェーン設定＆DMA 削減算出・ズーム連動 4 段階マルチ解像度波形ピラミッド（1×/4×/16×/64×）・3DGS `.ply` 入出力・Dolby Atmos 互換 ADM BWF (`bext`/`axml`/`chna`) エンコード＆検証
* `crates/core/src/v160_cinema_vfx.rs` — ローカル AI インペインティング＆ロトマット 2.0・マルチレイヤー Deep Compositing（Beer-Lambert 厳密分割＆`.vedeep` 入出力）・6DoF SLAM カメラ軌跡＆地面平面フィッティング・Camera RAW / CinemaDNG TIFF/IFD 入出力＆5×5 Malvar-He-Cutler デベイヤ
* `crates/core/src/v170_broadcast_mesh.rs` — NDI / SMPTE ST 2110-20/30 LAN バス（PTP IEEE 1588-2008・CRC-32 パケット・RFC 4566 SDP）・オフライン用語集ライブ字幕多言語翻訳＆WebVTT・P2P E2EE（ChaCha20+HMAC-SHA256）差分チャンク＆G.711 μ-law ボイス通話・Euphonix / Tangent カラーパネル双方向マッピング
* `crates/core/src/v180_cinema_archive.rs` — 自律マルチカム監督 AI＆感情曲線ペーシング・日英プロンプト対応プロシージャル 3D 世界（fBm 地形・気象・Craig Reynolds Boids 群衆）・SMPTE ST 429 DCP / ST 2067 IMF（CIE XYZ D65 12-bit 2.6γ ＆ CPL/PKL/ASSETMAP XML）・耐量子 WOTS+ (SHA-256) ハッシュ署名＆GF(2^8) Reed-Solomon 自己修復パリティ＆50 年再現マニフェスト
* `crates/core/src/v190_neural_icvfx.rs` — マルチスケール双方向 Horn-Schunck Optical Flow 2.0 ＆ 120/240fps フレーム補間・バーチャルプロダクション ICVFX（LED ウォール視差錐台＆モアレ低減＆Genlock 位相診断）・決定論プロシージャル Foley 48kHz 物理モデリング合成＆自動マーカー・ゼロ知識 C2PA 風来歴証明（SHA-256 マークル木コミットメント＆選択的開示検証）
* `crates/core/src/v200_neural_relight_4dgs.rs` — 固有画像分解（Albedo/Shading/Specular）＆仮想 3 点再ライティング・3DGS/4DGS ボリューメトリック非破壊彫刻＆時間変形再生・3D 鏡像法レイトレーシング室内残響 IR＆動的ドップラー効果・マルチシーン一括 QA オートパイロット（BT.1702 光過敏/黒味/True Peak/リップシンク自動修正）
* `crates/plugin-api/src/ecosystem_v2.rs` — 宣言的インスペクタ UI スキーマ・サンドボックス WASM 1.0 音声 DSP / トランジション / ジェネレータ ABI・SemVer 依存解決＆SHA-256 署名オフラインパッケージ管理
* `crates/audio/src/pro_daw.rs` / `crates/audio/src/atmos_mixer.rs` — Pure-Rust Radix-2 FFT/IFFT・8-Band パラメトリック EQ・STFT Phase Vocoder・STEM WAV＋AAF・Dolby Atmos 7.1.4/5.1.2/5.1 VBAP＋最大 16 移動 3D オブジェクト＆バイノーラル HRTF モニタ
* `crates/render/src/graph/` / `crates/render/src/v190_render.rs` / `crates/render/src/v200_render.rs` — `RenderGraph` コア合成＆並列バッチ描画・v19.0 Optical Flow 2.0/ICVFX/Foley/ZK-C2PA・**v20.0 第 18 WGSL シェーダー `INTRINSIC_RELIGHT_V200_WGSL`・固有画像分解再ライティング・4DGS 彫刻再生・物理音響部屋マップ HUD・QA オートパイロット HUD**
* `crates/app/src/timeline/` — `mod.rs`（タイムライン描画＆操作）・`actions.rs`（ミニマップ・分割・コピペ・ジャンプカット・ビート検出・ヘルパー）・`tests.rs`
* `crates/mcp/src/tools/` — **20 ドメイン別サブモジュール**（`edit_nle` / `vfx_motion` / `color_finishing` / `audio_voice` / `ai_collab` / `deliver_system` / `v70_unified` / `v80_cinema_audio` / `v90_broadcast_ecosystem` / `v100_spatial_cinema_os` / `v110_performance_gpu` / `v120_hdr_daw_typography` / `v130_cinema3d_vfx` / `v140_ecosystem_enterprise` / `v150_hyperreal_spatial` / `v160_cinema_vfx_pro` / `v170_broadcast_mesh` / `v180_cinema_archive` / `v190_neural_icvfx` / **`v200_neural_relight_4dgs`**）

## 2. 時間表現（有理数タイムベース）
* `ve_core::RationalTime` は `TICKS_PER_SECOND = 705_600_000`（Flicks）を採用しています。
* 24 / 23.976 / 29.97 / 30 / 59.94 / 60 / 120 / 240fps の映像フレームおよび 44.1kHz / 48kHz / 96kHz の音声サンプル位置を丸め誤差ゼロの整数で表現できます。

## 3. Command Bus と耐障害性・省メモリ永続化
* GUI・ハードウェアコントローラー（OSC/MIDI/Stream Deck/Euphonix/Tangent）・内蔵 MCP からの編集はすべて `ve_core::CommandBus::execute` を経由します。
* **Undo `Arc<Project>` 共有 ＆ Command Coalescing:** 隣接 Undo スナップショット（`prev.after == cur.before`）を `Arc` で自動共有して RAM 消費量を約 50% 削減しつつ、連続操作は `coalesce_key` で 1 Undo 単位へ統合します。
* **GUI ドラッグ排他ロック:** ユーザーがタイムラインやベジェハンドルをドラッグ中は `CommandSource::Mcp` を排他ブロックします。
* **クラッシュ復旧 ＆ FastBin スナップショット:** 実行成功したコマンドは `history.jsonl` へ即時追記・`sync_data()` されるほか、Git フレンドリーな `project.json` に加えて RLE＋FIPS 180-4 SHA-256 整合性検証付き高速バイナリスナップショット（`cache/project.fastbin`）、耐量子署名＋GF(2^8) 自己修復パリティアーカイブ、およびゼロ知識 C2PA 風来歴証明（マークル木コミットメント）をサポートします。

## 4. レンダリングパイプライン・ゼロコピー WGSL Compute・カラーマネジメント
1. **入力変換:** すべての素材（PNG / PSD / OpenEXR 16-bit Multi-Channel / 3DGS `.ply` / CinemaDNG `.dng` / テキストグリフ / 映像フレーム）は入口で **Linear sRGB + Premultiplied Alpha**（`Rgba16Float` 8 B/px 4K/8K フレームプール ＆ RAM プレビュー）へ変換します。
2. **評価順序 ＆ 適応スケーリング:**
   * Step 0: EMA ヒステリシス適応解像度（1/1→1/2→1/4・停止時 1/1 復帰）＋パス別マイクロ秒実測 `render_project_scene_profiled`＋`std::thread::scope` 並列フィルムストリップ生成
   * Step 1: 10,000+ クリップ区間木 $O(\log N)$ クエリ → キーフレーム＆エクスプレッション評価 → 縦書きルビ・幾何学リピーター・3D ベベル・スケルタル 3D キャラクター・Voronoi 破砕・3DGS/NeRF・立ち絵口パク・VTuber 2D メッシュ・2D Navier-Stokes 流体・PBD クロス・3D PBR → 個別エフェクト＆WASM プラグイン＆ロトブラシ
   * Step 2: トラックマット（Alpha / Luma ＆各反転） → グループ制御 → AviUtl2 風タイムラインフィルタオブジェクト → シーンチェンジ
   * Step 3: 最終合成（3D Z ソート / ノード合成グラフ） → 3-Way/3D LUT → ACEScg/OCIO → ProColorist → シネマ光学 VFX → VolumetricVFX → VisualShaderGraph → PhotoRelight3D → 35mm フィニッシング → HdrMastering → 360° 全天球＆空間 3D パス → v16.0 CameraRawDevelop/Inpaint/Deep/SLAM → v17.0 LiveMultilingualCaptions/BroadcastBusHud/P2pMeshPeerCursors/ColorPanelSurfaceHud → v18.0 ProceduralWorld3D/AutonomousDirectorHud/DcpImfMastering/PqArchiveSealHud → v19.0 OpticalFlowV2/VirtualProdIcvfx/ProceduralFoleyHud/ZkProvenanceBadge → **v20.0 NeuralRelight → Volumetric4Dgs → AcousticRayHud → QaAutopilotHud** → AccessibilityCvd → GPU Surface Direct Present → オプションのダークガラス調プロファイラ HUD
3. **組み込み WGSL Compute シェーダー（全 18 本・Naga 静的検証済・決定論 CPU フォールバック付）:**
   * `effects.wgsl` (v0.2) / `composite_compute.wgsl` (v1.0) / `color_grade_compute.wgsl` ＆ `video_scopes_compute.wgsl` (v3.0) / `fast_blend_mask.wgsl` ＆ `fast_aces_color_mgmt.wgsl` (v7.0) / `spatial_360_equirect.wgsl` ＆ `fluid_2d_advection.wgsl` (v10.0) / `zero_copy_composite_grade.wgsl` (v11.0) / `hdr_color_warper.wgsl` (v12.0) / `volumetric_relight_v130.wgsl` (v13.0) / `accessibility_cvd_v140.wgsl` (v14.0) / `gpu_surface_present_v150.wgsl` (v15.0) / `raw_debayer_v160.wgsl` (v16.0) / `broadcast_yuv_pack_v170.wgsl` (v17.0) / `dcp_xyz_d65_12bit_v180.wgsl` (v18.0) / `optical_flow_warp_v190.wgsl` (v19.0) / **`intrinsic_relight_v200.wgsl` (v20.0 — 固有画像分解 Albedo/Shading/Specular ＆ 仮想 3 点再ライティング)**

## 5. 内蔵 MCP サーバー仕様（全 144 ツール / 20 ドメイン）
* バインド先: `127.0.0.1:<ephemeral_port>`（`POST /mcp`、Streamable HTTP / JSON-RPC 2.0）
* 認証: アプリ起動ごとにランダム生成される `Authorization: Bearer <token>` が必須
* 公開ツール（全 **144 種** / **20 ドメイン**）: v0.1〜v20.0 **100/108 ロードマップ項目** を完全網羅。
