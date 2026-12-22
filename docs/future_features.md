# 機能追加ロードマップ（Future Features Roadmap）

> 更新日: 2026-12-22  
> **🏆 v30.0「Studio OS Apex Edition」（#137〜#140）完了 — 全ロードマップ 140/140 項目完全達成（全 184 MCP ツール / 30 ドメイン・全 28 本組み込み WGSL シェーダー・Pure Rust / ゼロ `unsafe` / ゼロ追加依存）**: **ハードウェア HDR キャリブレーション＆3D LUT ΔE2000 検証（第 28 本目 WGSL `HDR_DELTAE2000_V300_WGSL`）・クラッシュレス分散キャッシュ＆Git-like ブランチタイムライン・全 28 WGSL ＆ 184 MCP 回帰自動ゲート（Zero-Regression Harness）・Studio OS v30.0 Apex 完全認定スイート（140/140）** を実装しました！

## 全体マイルストーン俯瞰

```mermaid
flowchart LR
  V07["✅ v0.1〜v0.7.1\n基盤・AviUtl2/AE融合\nマスク・WASM・AI連携"]
  V08["✅ v0.8\nテキストベース編集\nビート検出・3D LUT/スコープ"]
  V09["✅ v0.9\nエクスプレッション\n.mogrtテンプレート・パーティクル"]
  V10["✅ v1.0 本番版\nマルチカム・HWデコード/並列合成\nプロ音声・配布エコシステム"]
  V20["✅ v2.0 フロンティア版\nノード合成空間・ローカルAI切り抜き\n自律AIディレクター・共同レビュー"]
  V21["✅ v2.1 シネマ＆クリエイター\nトーンカーブ/HSL/カラーマッチ\n手ぶれ補正/4点ピン・3D音響・キネティック字幕"]
  V30["✅ v3.0 ワールド＆GPU\nフルGPUコンピュート・glTF 3D PBR\nオフラインAI吹替・P2P CRDT同時編集"]
  V40["✅ v4.0 マスタースタジオ\nACEScg/OCIO・2D物理演算\n生成背景＆Foley SFX・放送QC＆HTML5レビュー"]
  V50["✅ v5.0 プロフィニッシング\n2Dボーン＆IK・自動BGM作曲\n速度曲線/カット検出・35mm仕上げ/EDL/FCPXML"]
  V60["✅ v6.0 クリエイターPro\nデータ可視化チャート・VFXペイント/ワイヤー消し\nポッドキャスト自動編集・マルチプラットフォーム納品"]
  V70["✅ v7.0 統合UX＆コアvNext\n6スタジオHub＆Ctrl+Kパレット・MCP分割\nGPUフレームプール・10k区間木/TCコンフォーム/AB比較"]
  V80["✅ v8.0 シネマVFX＆音響修復\n平面ホモグラフィ追跡＆ロトブラシ・SVGワープ\nシネマ光学ボケ/歪み・De-Reverb/ADR/Ambisonics"]
  V90["✅ v9.0 ライブ配信＆VTuber＆HW\nRTMP/SRTスイッチャー・VTuber 2Dメッシュ/VMC\nOSC/MIDI/StreamDeck・スマートDAM索引(90)"]
  V100["✅ v10.0 空間映像＆流体＆自律AI\n360°全天球＆空間3D・2D流体/クロス＆HDRI\nBVHリターゲット・分散レンダー＆100 MCP"]
  V110["✅ v11.0 ゼロコピーGPU＆8K即時エンジン\nVRAM常駐GPUグラフ(9 WGSL)・適応プロキシ先読み\nFastBin/SHA-256軽量化・プロファイラHUD(104 MCP)"]
  V120["✅ v12.0 シネマHDR＆DAW＆日本語組版2.0\nHLG/PQ 4000nit(10 WGSL)・パワーウィンドウ/カラーワーパー\nPhase Vocoder DAW・縦書き/ルビ＆3Dベベル(108 MCP)"]
  V130["✅ v13.0 次世代3Dシネマ＆ボリューメトリックVFX\nglTF/VRMスキニング・WGSLビジュアルシェーダー(11 WGSL)\nVoronoi破壊/流体連成・EXR16bit＆Z深度再照明(112 MCP)"]
  V140["✅ v14.0 オープン制作OS＆スウォームAI\nブランドデザインシステム・スタイル学習120 MCP(14ドメイン)\nWASMプラグインv2・長期互換CI＆WCAG AAA(12 WGSL)"]
  V150["✅ v15.0 Hyper-Real GPU・3DGS・Atmos\nGPU直結スワップチェーン(13 WGSL)・並列フィルムストリップ/波形ピラミッド\n3DGS(.ply)/NeRF合成・Dolby Atmos ADM BWF(124 MCP)"]
  V160["✅ v16.0 Cinema VFX Studio Pro\nローカルAIインペインティング＆ロト2.0・Deep合成(.vedeep)\n6DoF SLAMカメラ追跡・RAW/DNGデベイヤ(14 WGSL / 128 MCP)"]
  V170["✅ v17.0 Pro Broadcast & Cloud-Free Mesh\nNDI/ST2110互換LANバス(15 WGSL)・ライブ多言語字幕\nP2P E2EE同期＆音声通話・カラーパネル連携(132 MCP)"]
  V180["✅ v18.0 Autonomous Cinema & PQ Archive\n自律マルチカム監督AI・プロシージャル3D世界＆Boids群衆\nSMPTE DCP/IMF(16 WGSL)・耐量子WOTS+＆RSアーカイブ(136 MCP)"]
  V190["✅ v19.0 Neural Optical Flow & ICVFX\nOptical Flow 2.0(17 WGSL)・ICVFX LEDウォール\nプロシージャルFoley・ZK C2PA来歴証明(140 MCP)"]
  V200["✅ v20.0 Neural Relight & 4DGS & Spatial Audio 2.0\n固有画像分解リライティング(18 WGSL)・4DGS彫刻\n物理音響レイトレーシングIR・一括QAオートパイロット(144 MCP)"]
  V210["✅ v21.0 Live Studio OS & QC Scopes\n分散LAN GPUレンダーファブリック・AR仮想セット(19 WGSL)\nOSC/MIDI/DMX512＆LTC同期・CIE 1931/3D LUT/TruePeak(148 MCP)"]
  V220["✅ v22.0 OpenUSD Native & Studio OS Complete\nPure-Rust OpenUSD(.usda)・番組バイブル一貫性AI\nバイナリ差分パッチ(.vepatch)・152 MCP＆20 WGSL統合"]
  V230["✅ v23.0 Spatial MV-HEVC & ACES 2.0 & 4-Stem & Film Lab\nMV-HEVC視差最適化(21 WGSL)・OCIO v2/ACES 2.0 DRT\n4-Stem音楽分離・16/35/65mmフィルムラボ(156 MCP)"]
  V240["✅ v24.0 Pro Interchange 2.0 & Multi-View Wall\nAlembic/FBX往復・4/9/16マルチビュー(22 WGSL)\nタイポ物理・EBU-TT-D/TTML/IMSC1.1字幕(160 MCP)"]
  V250["✅ v25.0 Autonomous Finishing & Control Surface 3.0\nColorChecker自動カラーマッチ(23 WGSL)・ローリングシャッター補正\nMIDI 2.0/Mackie HUI・マルチリージョン自動ローカライズ(164 MCP)"]
  V260["✅ v26.0 Studio OS Ultra & Benchmark Certified\n24/7 SCTE-35プレイアウト(24 WGSL)・LTO/LTFSパリティ\n24 WGSLマイクロベンチ＆168 MCP完全認定(124/124)"]
  V270["✅ v27.0 Finishing VFX, Mastering & Chapters\nレンズ歪み/アナモルフィック(25 WGSL)・3バンドTrue-Peak\n自動リップシンクViseme・4形式チャプター(172 MCP)"]
  V280["✅ v28.0 Cinema Denoise, Projection & Speech\n時間軸デノイズ(26 WGSL)・3Dカメラプロジェクション\n対話ノイズ除去・IMF差分パッケージ(176 MCP)"]
  V290["✅ v29.0 Pro Keyer, Continuity & WebRTC\nスピル抑制Pro Keyer(27 WGSL)・ショット連続性監査\nReaper/AAF連携・WebRTC試写ルーム(180 MCP)"]
  V300["✅ v30.0 Studio OS Apex Edition\nHDR Delta-E 2000検証(28 WGSL)・ブランチタイムライン\n回帰自動ゲート＆140/140完全認定(184 MCP)"]

  V07 --> V08 --> V09 --> V10 --> V20 --> V21 --> V30 --> V40 --> V50 --> V60 --> V70 --> V80 --> V90 --> V100 --> V110 --> V120 --> V130 --> V140 --> V150 --> V160 --> V170 --> V180 --> V190 --> V200 --> V210 --> V220 --> V230 --> V240 --> V250 --> V260 --> V270 --> V280 --> V290 --> V300
```

| バージョン | テーマ | 含まれる項目 | ステータス |
| :--- | :--- | :--- | :---: |
| **v0.1〜v0.4** | コアエンジン・AE/AviUtl2 基礎・GPU オフロード・AI/MCP 基盤 | Phase 1a〜4, A-1〜A-6, B-1〜B-7 | ✅ 完了 |
| **v0.5** | 日常編集の直感操作・高速プレビュー・縦動画対応 | #1〜#3 | ✅ 完了 |
| **v0.6** | 量産ワークフロー・ダッキング・他ソフト互換・バッチ書き出し | #4〜#7 | ✅ 完了 |
| **v0.7 / v0.7.1** | ベジェマスク・トラッカー・WASM・ハイライト・プリセット＆UI 完成 | #8〜#10 + Polish | ✅ 完了 |
| **v0.8** | 爆速カット＆音ハメ＆カラーグレーディング強化 | **#11〜#13** | ✅ 完了 |
| **v0.9** | AE 級プロシージャル表現・テンプレート量産・高度 2D/3D 合成 | **#14〜#16** | ✅ 完了 |
| **v1.0** | プロダクション完成版（マルチカム・HW 並列性能・プロ音声・配布基盤） | **#17〜#20** | ✅ 完了 |
| **v2.0** | 次世代 AI ＆ ノード合成・共同編集フロンティア | **#21〜#24** | ✅ 完了 |
| **v2.1** | シネマ＆クリエイタースタジオ（プロ色調・VFX・3D 空間音響・キネティック字幕） | **#25〜#28** | ✅ 完了 |
| **v3.0** | フル GPU ＆ 3D ワールド ＆ オフライン AI 吹替 ＆ リアルタイム CRDT 共同編集 | **#29〜#32** | ✅ 完了 |
| **v4.0** | マスタースタジオ（ACEScg/OCIO・2D 物理演算・生成背景/Foley SFX・放送 QC/HTML5） | **#33〜#36** | ✅ 完了 |
| **v5.0** | プロフィニッシング＆リギング（2D IK・自動 BGM・速度曲線/カット検出・EDL/FCPXML） | **#37〜#40** | ✅ 完了 |
| **v6.0** | クリエイター Pro スタジオ（データチャート・VFX ペイント/消し・ポッドキャスト・マルチ納品） | **#41〜#44** | ✅ 完了 |
| **v7.0** | Unified Studio UX & Core Architecture vNext（6 スタジオ Hub・`Ctrl+K`・MCP 分割・GPU プール・区間木/TC コンフォーム/AB 比較） | **#45〜#48** | ✅ 完了 |
| **v8.0** | Pro Cinema VFX, Motion Foundry & Audio Restoration（平面追跡/ロト・SVG ワープ・光学 VFX・音響修復/ADR/Ambisonics） | **#49〜#52** | ✅ 完了 |
| **v9.0** | Live Broadcast, VTuber & Hardware Ecosystem（RTMP/SRT スイッチャー・VTuber メッシュ/VMC・OSC/MIDI/StreamDeck・スマート DAM） | **#53〜#56** | ✅ 完了 |
| **v10.0** | Spatial Computing, Physics Fluids & Autonomous Cinema OS（360°/空間 3D・流体/クロス＆HDRI・BVH リターゲット・分散レンダー＆100 MCP） | **#57〜#60** | ✅ 完了 |
| **v10.1** | 最適化＆軽量化ハードニング（Undo `Arc` 50% 省メモリ・RAM プレビュー f16 50% 削減＆ゼロクローン再生・テキスト BBox LRU・LUT `Arc`・合成/ブラー/回転/スコープ高速化） | Performance & Memory | ✅ 完了 |
| **v11.0** | Zero-Copy GPU Engine, Real-Time 8K & Native Studio Performance（ゼロコピー GPU グラフ・適応 8K＆スマート先読み・FastBin SHA-256 省メモリ・プロファイラ HUD＆104 MCP） | **#61〜#64** | ✅ 完了 |
| **v12.0** | Cinema Color Science, HDR Mastering, Pro DAW & Typography 2.0（PQ/HLG 4000nit＆Dolby XML・Power Window/6×6 カラーワーパー/2383 フィルム・8-Band EQ/Phase Vocoder/STEM+AAF・縦書きルビ/リピーター/3D ベベル＆108 MCP） | **#65〜#68** | ✅ 完了 |
| **v13.0** | Next-Gen 3D Cinema, Volumetric VFX & Procedural Simulation（glTF/VRM LBS スキニング＆モーフ・3D ボリューメトリック＆ビジュアル WGSL・Voronoi 破砕＆流体連成・OpenEXR 16-bit＆3D リライティング＆112 MCP） | **#69〜#72** | ✅ 完了 |
| **v14.0** | Open Ecosystem, Autonomous Production Studio & Enterprise Scale（ブランドデザインシステム＆シリーズ同期・スタイル学習＆DSL/SSIM 視覚検証＆120 MCP・WASM v2 パッケージ管理・全互換回帰 CI＆WCAG AAA/CVD＆12 WGSL） | **#73〜#76** | ✅ 完了 |
| **v15.0** | Hyper-Real GPU Engine, 3D Gaussian Splatting & Spatial Atmos Audio（GPU プレビュー直結スワップチェーン＆13 WGSL・並列フィルムストリップ＆4 段階波形ピラミッド・3DGS `.ply`/NeRF 合成・Dolby Atmos ADM BWF＆3D 空間音響＆124 MCP） | **#77〜#80** | ✅ 完了 |
| **v16.0** | Cinema VFX Studio Pro（ローカル AI インペインティング＆ロトマット 2.0・マルチレイヤー Deep Compositing・6DoF SLAM カメラ追跡＆AR オクルージョン・Camera RAW/DNG/ARRIRAW デベイヤ＆14 WGSL＆128 MCP） | **#81〜#84** | ✅ 完了 |
| **v17.0** | Pro Broadcast, Live Motion & Cloud-Free Mesh（NDI/SMPTE ST 2110 互換 LAN 低遅延バス＆15 WGSL・ライブ字幕翻訳＆多言語焼込配信・P2P E2EE 素材同期＆カーソル通話・Euphonix/Tangent カラーパネル＆132 MCP） | **#85〜#88** | ✅ 完了 |
| **v18.0** | Next-Gen Autonomous Cinema & Post-Quantum Long-Term Archive（自律マルチカム監督 AI＆感情曲線最適化・プロシージャル 3D 世界/気象/Boids 群衆・SMPTE DCP/IMF マスタリング＆16 WGSL・耐量子 WOTS+＆GF(2^8) RS 50 年アーカイブ＆136 MCP） | **#89〜#92** | ✅ 完了 |
| **v19.0** | Neural Optical Flow, Virtual Production & Generative Cinema Foundry（Optical Flow 2.0＆120/240fps 補間＆17 WGSL・ICVFX LED ウォール視差錐台・プロシージャル Foley 48kHz・ゼロ知識 C2PA 風来歴証明＆140 MCP） | **#93〜#96** | ✅ 完了 |
| **v20.0** | Neural Relighting, 4DGS Volumetric Editing & Spatial Audio 2.0（固有画像分解リライティング＆18 WGSL・4DGS 彫刻＆再生・物理音響レイトレーシング室内 IR＆ドップラー・一括 QA オートパイロット＆144 MCP） | **#97〜#100** | ✅ 完了 |
| **v21.0** | Collaborative Live Production Cloud-Free OS & Hardware Ecosystem 2.0（分散 LAN GPU レンダーファブリック・リアルタイム AR 仮想セット＆19 WGSL・OSC/MIDI/DMX512＆LTC 舞台同期・プロフェッショナル QC スコープ群＆148 MCP） | **#101〜#104** | ✅ 完了 |
| **v22.0** | Autonomous Story Engine, OpenUSD Native & Studio OS Complete（Pure-Rust OpenUSD `.usda` 往復・マルチエピソード番組バイブル一貫性 AI・バイナリ差分パッチ `.vepatch`・152 MCP＆20 WGSL 統合診断スイート） | **#105〜#108** | ✅ 完了 |
| **v23.0** | Immersive Spatial MV-HEVC, ACES 2.0/OCIO v2, 4-Stem Music Mixer & Film Print Lab（Spatial Video 視差＆コンフォート＆21 WGSL・OCIO v2/ACES 2.0 DRT・4-Stem 音楽分離・16/35/65mm フィルムラボ＆156 MCP） | **#109〜#112** | ✅ 完了 |
| **v24.0** | Pro Interchange 2.0, Motion Design Physics & Live Multi-View Wall（Alembic/FBX ASCII 往復・4/9/16 マルチビュー＆22 WGSL・タイポグラフィ物理・EBU-TT-D/TTML/IMSC1.1 字幕＆160 MCP） | **#113〜#116** | ✅ 完了 |
| **v25.0** | Autonomous Finishing, Shot Matching AI & Hardware Control Surface 3.0（ColorChecker 24 パッチ自動カラーマッチ＆23 WGSL・ローリングシャッター＆ブリージング補正・MIDI 2.0/Mackie HUI・マルチリージョン自動ローカライズ＆164 MCP） | **#117〜#120** | ✅ 完了 |
| **v26.0** | Studio OS Ultra — Zero-Downtime Live Play-Out, Archival Vault 2.0 & Complete Benchmark Suite（24/7 SCTE-35 プレイアウト＆24 WGSL・LTO/LTFS パリティ管理・24 WGSL マイクロベンチ＆168 MCP 完全認定・124/124 完全達成） | **#121〜#124** | ✅ 完了 |
| **v26.1 / v26.1.1** | UI/UX 全面刷新 ＆ 実機試運転パッチ（OS CJK フォント自動登録・2 カラム Master-Detail Hub・日英 i18n・スリムヘッダー/ステータスバー・`Ctrl+S`/キーマップ完全連動・起動フレーム＆CJK ギズモ枠最適化） | UI/UX Overhaul | ✅ 完了 |
| **v27.0** | Finishing VFX, Pro Mastering, Auto Lip-Sync & Interactive Chapters（Brown-Conrady レンズ歪み＆アナモルフィック＆25 WGSL・3 バンドマスタリング＆4x True-Peak リミッタ・JA/EN 自動リップシンク音素＆Viseme・4 形式チャプター一括オーサリング＆172 MCP） | **#125〜#128** | ✅ 完了 |
| **v28.0** | Cinema Denoise, 3D Projection, Speech Enhancer & Supplemental IMF（時間軸 NLM/ウェーブレットデノイズ＆26 WGSL・3D カメラプロジェクション＆マット合成・対話スペクトル除去/デエッサー・IMF 差分パッケージ＆176 MCP） | **#129〜#132** | ✅ 完了 |
| **v29.0** | Pro Chroma Keyer, Continuity AI, DAW Interchange & WebRTC Review（スピル抑制＆エッジデコンタミ Pro Keyer＆27 WGSL・180 度ルール＆衣装連続性監査 AI・Reaper `.rpp`/AAF 拡張交換・低遅延 WebRTC/WHIP リモート試写＆180 MCP） | **#133〜#136** | ✅ 完了 |
| **v30.0** | Studio OS v30.0 Apex Edition（HDR キャリブレーション＆Delta-E 2000 3D LUT 検証＆28 WGSL・Git-like ブランチタイムライン＆分散キャッシュ・全 28 WGSL/184 MCP 回帰ゲート・140/140 Apex 完全認定） | **#137〜#140** | ✅ 完了 |

---

## ✅ v0.8（実装済み）：爆速カット ＆ 音ハメ ＆ カラーグレーディング強化

### 11. ~~テキストベース編集（文字起こし連動リップルカット ＆ フィラー自動除去）~~ ✅ 実装済み（v0.8）
- **目的**: Premiere Pro / Descript のように、文字起こしテキストを文章エディタ感覚で削る・並べ替えるだけで動画本編を高速に粗編集できるようにする。
- **実装内容**:
  - `ve-core`: `text_edit` モジュール — 字幕・文字起こしタイムスタンプ区間と連動レイヤー（動画・音声・字幕等）を解決し、選択区間の削除（`build_text_based_delete_commands`）および前後スワップ並べ替え（`build_text_based_reorder_commands`）を 1 ステップ Undo 可能な `EditCommand::Batch` へ変換
  - `ve-core`: 日本語・英語フィラー検出（`analyze_fillers` / `extract_transcript_entries`）およびセリフ内フィラー語句一括掃除（`build_strip_filler_words_commands`）
  - `ve-app`: `AudioAi3DPanel` に文字起こし連動パネル（クリックシーク、複数選択＆1 クリック連動リップルカット、⬆/⬇ 並べ替え、フィラー一括カット＆語句掃除）を統合
  - `ve-mcp`: AI エージェントから実行できる `text_based_edit` ツール

### 12. ~~BGM ビート自動検出 ＆ ビートスナップ編集（音ハメ・MV・ショート動画向け）~~ ✅ 実装済み（v0.8）
- **目的**: 音楽のテンポ（BPM）と拍位置を自動解析し、カット割りやテロップ出現をリズムへ吸い付かせる。
- **実装内容**:
  - `ve-audio`: Pure-Rust 低域重み付きオンセット強度＋自己相関 BPM 推定＋位相アライメント（`detect_audio_beats` / `detect_beats_from_waveform`）
  - `ve-core`: ビート自動カット（`build_beat_cut_commands`）・最寄りビート整列（`build_snap_to_beats_commands`）・小節/全拍マーカー一括配置（`build_beat_markers_command`）
  - `ve-app`: タイムライン「🥁 ビート検出」バー・ビートグリッド縦線（小節頭ゴールド / 拍シアン）・ドラッグ/トリムのビート自動吸着
  - `ve-mcp`: BGM 解析・ビートマーカー配置・音ハメカットを行う `detect_beats` ツール

### 13. ~~`.cube` 3D LUT 対応 ＆ リアルタイム色調スコープ（Waveform / Parade / Vectorscope）~~ ✅ 実装済み（v0.8）
- **目的**: 映画調・Vlog 調の色作りをプロ品質で再現し、目視に頼らず客観的な露出・色バランス確認を可能にする。
- **実装内容**:
  - `ve-render`: Adobe / DaVinci Resolve 標準 `.cube` 3D LUT パーサ＋四面体補間（`CubeLut3D::sample_tetrahedral`）、組み込みシネマルック 3 種＋`emit_sample_cube_luts`、および `RenderGraph` 最終段統合（プレビュー／RAM／書き出し／MCP 完全一致）
  - `ve-core` / `ve-render`: 非破壊 `SceneColorGrade`（露出・コントラスト・彩度・色温度・ティント・3-Way Lift/Gamma/Gain・LUT 強度）と `EditCommand::SetSceneColorGrade`（Undo 対応）
  - `ve-render` / `ve-app`: ドラッグ操作可能な 3-Way カラーホイール＆`.cube` ブラウザ、およびリアルタイムビデオスコープ（輝度 Waveform・RGB パレード・ベクトルスコープ・RGBY ヒストグラム・4 分割表示＋IRE/Clip/Crush 統計）
  - `ve-mcp`: カラーグレーディング＆LUT 適用・サンプル生成を行う `set_color_grade` ツール

---

## ✅ v0.9（実装済み）：AE 級プロシージャル演出 ＆ テンプレート量産

### 14. ~~Pure-Rust エクスプレッションエンジン（式アニメーション）~~ ✅ 実装済み（v0.9）
- **目的**: キーフレームを手打ちせずに、自然なカメラ揺れ・無限ループ・音声連動・他レイヤー追従を数行の式で記述できるようにする。
- **実装内容**:
  - `ve-core`: `expression` モジュール — ゼロ `unsafe`・決定論的サンドボックス再帰下降パーサ＆ステップ上限付きバイトコード VM（`time`, `local_time`, `duration`, `progress`, `fps`, `frame`, `value`, `wiggle(freq, amp[, octaves])`, `noise`, `random`, `sin`/`cos`/`pow`/`clamp`/`linear`/`ease`, `loopOut("cycle"|"pingpong"|"offset"|"continue")`, `audio_band("low"|"mid"|"high"|"rms")`, `layer("名前").x`）＋キーフレーム焼き込み `build_bake_expression_command`
  - `ve-app`: インスペクタ式エディタ（リアルタイム評価値・構文エラー即時表示・プリセットスニペット・Bake ボタン）およびグラフエディタ上の式カーブ可視化（紫ライン＋ワンクリック Bake）
  - `ve-mcp`: AI が式の設定・解除・評価・Bake を行える `set_expression` ツール

### 15. ~~モーショングラフィックス テンプレート（`.mogrt` 相当）＆ プロジェクトテンプレート~~ ✅ 実装済み（v0.9）
- **目的**: 凝った OP/ED・見出しテロップ・告知カードを一度作れば、以後はタイトル文言や色・画像を差し替えるだけで何度でも量産できるようにする。
- **実装内容**:
  - `ve-core`: `template` モジュール — `MotionTemplate` / `TemplateBinding` / `ProjectTemplate`、レスポンシブ時間伸縮 `apply_responsive_time_stretch`（イントロ／アウトロ保護・中間のみ伸縮）、標準モーショングラフィックス 3 種＆プロジェクト雛形 3 種、`ProjectFolder` の `templates/*.json` / `templates/projects/*.json` 永続化 CRUD、`EditCommand::UpdateTemplateInstance`（Undo 対応）
  - `ve-app`: テンプレートギャラリーからのワンクリック配置、選択時に公開パラメータだけを集約した専用編集カード、現シーンのテンプレート保存、およびプロジェクト雛形からの新規作成／保存 UI
  - `ve-mcp`: テンプレート一覧・配置・公開パラメータ差し替え・シーン保存を行う `manage_templates` ツール

### 16. ~~高度な 2D/3D 合成：パーティクル・自由ベクターシェイプ・モーションブラー~~ ✅ 実装済み（v0.9）
- **目的**: 外部素材に頼らずソフト単体で高品質なモーショングラフィックス・演出エフェクトを完結できるようにする。
- **実装内容**:
  - `ve-core` / `ve-render`: 決定論的シード 2D/3D パーティクルエミッター `ParticleEmitter`（紙吹雪・雪・火花・光粒・集中線・スピードライン、シークしても完全一致）
  - `ve-core` / `ve-render`: 自由ベジェベクターシェイプ `VectorShape`（単色・線形グラデーション塗り・破線ストローク・**トリムパスアニメーション** `trim_start`/`trim_end`/`trim_offset`、星/矢印/ウェーブ下線/吹き出し/破線リング）
  - `ve-core` / `ve-render` / `ve-app` / `ve-mcp`: 3D カメラ空間のディレクショナル／ポイントライト＆ドロップシャドウキャッチャー（`Light3D`）、シャッター角度ベース サブフレーム合成モーションブラー（プレビュー軽量 / 書き出し高品質自動切替 `MotionBlurConfig`）、および MCP `set_scene_motion_blur` ツール

---

## ✅ v1.0（実装済み・プロダクション完成版）：長尺・大規模・プロ品質の完成

### 17. ~~マルチカメラ編集 ＆ 音声相互相関による自動同期~~ ✅ 実装済み（v1.0）
- **目的**: 複数カメラ撮影・画面録画＋別録り高音質マイク・コラボ配信素材をワンクリックで完全同期し、テンポ良くスイッチング編集できるようにする。
- **実装内容**:
  - `ve-audio`: 2 段階正規化相互相関（500Hz RMS エンベロープ粗探索 → 8kHz 波形精密探索、`estimate_audio_offset_xcorr`）によるサブフレーム精度（0.125ms）の自動オフセット検出
  - `ve-core` / `ve-app`: 一括同期整列（`build_multicam_sync_align_commands`）・2×2 / 3×3 同時プレビューグリッド＆数字キー `1`〜`9` ライブスイッチング記録・タイムライン確定（`build_multicam_switch_cut_commands`）
  - `ve-mcp`: 複数カメラの自動同期＆切替カット組み立てを行う `sync_multicam` ツール

### 18. ~~パフォーマンス革命：HW デコード ＆ マルチスレッド並列合成 ＆ 永続ディスクキャッシュ~~ ✅ 実装済み（v1.0）
- **目的**: 4K 60fps・多レイヤー・長時間プロジェクトでも軽快に動作する商用ソフト並みの応答性を実現する。
- **実装内容**:
  - `ve-media`: FFmpeg HW デコード自動検出（`d3d11va` / `dxva2` / `vaapi` / `videotoolbox`）＆安全 Software フォールバック（`open_video_stream_with_hwaccel`）、解像度・コーデック可変プロキシ生成（`ProxyProfile` / `ProxyCodec::H264Fast` / `MjpegIntra`）
  - `ve-render`: マルチスレッド並列バッチレンダリング（`render_frame_batch_parallel`）と、`@compute @workgroup_size(8, 8)` WGSL コンピュートシェーダーコンポジタ（`WgpuComputeCompositor` / `composite_compute.wgsl`）
  - `ve-core` / `ve-app`: SSD 永続フレームキャッシュ（`PersistentFrameCache` / `cache/frames/` コンテンツハッシュ＋LRU 管理）を `RenderGraph` と `RamPreviewManager` へ統合し、再起動後もキャッシュ済みフレームを即時再利用

### 19. ~~ノンリニア編集プロ機能 ＆ 音声ポストプロダクション完成~~ ✅ 実装済み（v1.0）
- **目的**: 実務の長尺編集・仕上げ作業で必要になる細部の NLE 操作と音声マスタリング機能を網羅する。
- **実装内容**:
  - タイムライン高度操作: スリップ／ロール／スライドトリム（`EditCommand::SlipTrim` / `RollTrim` / `SlideTrim`）、クリップグルーピング＆A/V リンク解除（`Ctrl+G` / `Ctrl+Shift+G` / `SetGroupId`）、タイムライン上のボリューム（黄）・パン（シアン）オートメーションカーブ直接描画、トラックミキサー（`SetLayerMixer`：フェーダー/パン/ソロ/ミュート/バス/Aux リバーブセンド）、マイク直接アフレコ録音（`VoiceoverRecorder`）
  - 音声クリーンアップ: Pure-Rust STFT スペクトル減算ノイズリダクション（`noise_reduction`）、ダイナミック LPF ディエッサー（`de_esser`）、オフライン Mid/Side＋帯域ボーカル／BGM 分離（`separate_vocal_bgm_stems`）
  - 仕上げ・受け渡し: 書き出し前検証チェックリスト（`validate_project_delivery`）、Pure-Rust IEEE CRC-32 ZIP アーカイブパッケージ化（`archive_project_to_zip`）、Rec.709 SDR タグ＆HDR10 PQ 10-bit（BT.2020 / ST 2084 / `yuv420p10le`）書き出し、MCP `nle_pro_edit` / `validate_and_package_project`

### 20. ~~v1.0 品質保証・カスタマイズ・配布エコシステム~~ ✅ 実装済み（v1.0）
- **目的**: OSS プロジェクトとして誰もが安心して日常利用・拡張開発・配布できる完成度へ仕上げる。
- **実装内容**:
  - `ve-core` / `ve-app` / `ve-mcp`: カスタムキーバインド（`AviUtl2` / `Premiere Pro` / `DaVinci Resolve` / `After Effects` プリセット＆JSON 入出力）、多言語 UI（日本語 / 英語 `tr`）、テーマ 4 種（Dark Studio / Midnight OLED / High Contrast / Light Daylight）＆フォント倍率アクセシビリティ、`manage_ecosystem` ツール
  - `ve-core` / `ve-app`: FIPS 180-4 Pure-Rust SHA-256 署名検証＆サンドボックス権限明示付き公式拡張レジストリブラウザ（`official_registry_catalog` / `verify_and_install_extension`）
  - 配布自動化＆品質保証: Windows `winget` マニフェスト（`packaging/winget/`）・macOS Universal `.app` Bundle・Linux AppDir（`packaging/linux/ve-app.desktop`）対応 `.github/workflows/release.yml`、およびゴールデン視覚回帰テストスイート（`crates/render/tests/visual_regression.rs`）

---

## ✅ v2.0（実装済み・フロンティア版）：次世代 AI ＆ ノード合成・共同編集フロンティア

### 21. ~~ノードベース合成グラフ（第 3 ワークスペース：Fusion / Nuke スタイル）~~ ✅ 実装済み（v2.0）
- **目的**: メイン編集空間／モーション合成空間に加え、複雑なエフェクト分岐・チャンネル分離（RGB/Alpha/Luma/3D Depth）・マスク合流・3D 深度フォグを視覚的に配線できる第 3 ワークスペースを導入し、レイヤー編集とシームレスに双方向往復できるようにする。
- **実装内容**:
  - `ve-core`: `node_graph` モジュール — `NodeCompositeGraph`・11 種ノード（`LayerInput` / `SolidColor` / `Effect` / `ChannelSplit` / `ChannelMerge` / `Transform` / `Merge`［`mask` 入力付き］/ `MaskCombine` / `ColorCorrect` / `DepthFog` / `Output`）、Kahn トポロジカルソート＆サイクル検出、自動整列、双方向変換（`NodeCompositeGraph::from_scene_layers` ＆ `sync_node_graph_to_scene_layers`）、`EditCommand::SetNodeGraph`（Undo 対応）
  - `ve-render`: `node_eval::evaluate_node_composite_graph` を `RenderGraph` に統合し、ノードグラフ有効時に 3D 深度パケット付きでトポロジカル評価
  - `ve-app` / `ve-mcp`: 第 3 ワークスペース `WorkspaceMode::NodeComposite`＆`Pane::NodeGraph`（ドラッグ配置・ベジェ配線・バイパス・ズーム/パン・ノードインスペクタ・双方向同期ボタン）および MCP `manage_node_graph` ツール

### 22. ~~ローカル AI セグメンテーション ＆ インテリジェント自動リフレーム~~ ✅ 実装済み（v2.0）
- **目的**: クラウド送信ゼロ・オフライン完結のローカル推論により、グリーンバック不要の人物切り抜き・顔/被写体追尾 9:16 自動リフレーム・ローカル超解像・滑らかオプティカルフロースローを実現する。
- **実装内容**:
  - `ve-render`: `ai_vision` モジュール — 完全オフライン保証 `LocalVisionBackend`（Pure-Rust 内蔵エンジン＋オプショナル `models/*.onnx` / `VE_LOCAL_ONNX_BIN` ローカル検出）、グリーンバック不要の人物切り抜き `apply_ai_segmentation`（外周背景クラスタ＋肌色保護＋エッジ保存ジョイントバイラテラル精製＋背景色デスピル、`ai_segment` エフェクト統合）、顔/肌色＋動き＋エッジ顕著性＋ゼロ位相平滑化による `analyze_scene_auto_reframe`＆`build_auto_reframe_commands`、Lanczos-3＋エッジ誘導ローカル超解像（`upscale_super_resolution` / `ai_super_res`）、双方向オクルージョン保護オプティカルフロー補間（`estimate_optical_flow` / `interpolate_frame_optical_flow`）を `RenderGraph` の `PlaybackSettings::optical_flow_interp` へ統合
  - `ve-app` / `ve-mcp`: フロンティアスタジオ「🧠 ローカル AI ビジョン」タブ（軌跡プレビュー付き）および MCP `run_local_ai_vision` ツール

### 23. ~~マルチエージェント AI 編集ディレクター（MCP オーケストレーション ＆ 編集レシピ）~~ ✅ 実装済み（v2.0）
- **目的**: 内蔵 MCP ツール群を土台に、複数専門ロールによる「企画・台本 → 素材選定 → 粗編集 → 演出/音声 → `render_frame_preview` 視覚自己検査」を人間承認ゲート付きで再現・共有できるようにする。
- **実装内容**:
  - `ve-core`: `recipe` モジュール — `EditRecipe`・`AgentRole`（5 専門ロール）・`VisualCheckExpectation`・Pure-Rust ゼロ依存 YAML/JSON シリアライザ＆パーサ（`serialize_recipe_yaml` / `parse_recipe_json_or_yaml`）・`{{var}}` 変数展開・履歴マクロ自動記録（`record_recipe_from_commands`）・標準ディレクターレシピ 3 種・`ProjectFolder::recipes_dir()` 永続化 CRUD
  - `ve-mcp` / `ve-app`: `director` オーケストレータ（デッドロック・再帰安全、`start_recipe_run` / `run_recipe_until_gate` / `approve_current_gate` / `reject_current_gate`［Undo ロールバック対応］/ `inspect_preview_frame_metrics` 視覚自己検査）、MCP `orchestrate_edit_recipe` ツール（全 **58 MCP ツール**）、およびフロンティアスタジオ「🤖 AI 編集ディレクター」UI

### 24. ~~共同編集・差分マージ ＆ タイムコードレビュー（Git-Friendly NLE）~~ ✅ 実装済み（v2.0）
- **目的**: 1 フォルダ管理＋決定論的 JSON スキーマの強みを活かし、タイムライン視覚 Diff・3-Way 意味的ブランチマージ・Frame.io / YouTube レビューコメント連携を実現する。
- **実装内容**:
  - `ve-core`: `collab` モジュール — 意味的タイムライン差分 `diff_projects` / `format_diff_report`、3-Way 意味的ブランチマージ `merge_projects_three_way`（非競合自動統合＋`KeepOurs`/`KeepTheirs`/`KeepBothDuplicate` 競合解決＋1 ステップ Undo 可能な `EditCommand::ReplaceProjectSnapshot`）、Frame.io CSV/JSON＆YouTube タイムスタンプコメント入出力（`import_review_comments_csv` / `json` / `import_youtube_review_comments` / `export_review_comments_csv`）、ステータス別カラー付きタイムラインマーカー自動変換（`build_review_comments_to_markers_commands`）、および `ProjectFolder::snapshots_dir()` CRUD
  - `ve-app` / `ve-mcp`: フロンティアスタジオ「🤝 共同編集・Diff＆レビュー」UI（カラー付き Diff・クリックシーク・3-Way 競合解決ラジオ・Frame.io/YouTube レビュー入出力）および MCP `collab_diff_and_review` ツール

---

## ✅ v2.1（実装済み・シネマ＆クリエイタースタジオ）：プロ色調・VFX・3D 空間音響・キネティック字幕

### 25. ~~プロ・カラーグレーディング完成（RGB トーンカーブ・HSL 二次色補正・自動ショットカラーマッチ）~~ ✅ 実装済み（v2.1）
- **目的**: 3-Way ホイール＆`.cube` 3D LUT に加え、DaVinci Resolve 相当の精細なトーンカーブ操作・特定色相の二次抽出補正・複数カット間の自動色合わせを非破壊で完結させる。
- **実装内容**:
  - `ve-core` / `ve-render`: `ColorCurves`（Master/R/G/B 制御点＋S-Curve/Film Fade/Warm Cinema プリセット）と Fritsch-Carlson 単調 3 次エルミートスプライン補間 `evaluate_tone_curve_lut`（オーバーシュート無し）、`HslQualifier`＆`apply_hsl_qualifier_rgb`（色相・彩度・輝度レンジソフト抽出＋色相シフト/彩度/輝度補正＋非選択モノクロ暗転マット可視化）、および Reinhard 方式統計カラーマッチ `compute_auto_color_match` を `apply_scene_color_grade` へ統合
  - `ve-app` / `ve-mcp`: シネマ＆クリエイタースタジオ「🎨 トーンカーブ / HSL / カラーマッチ」タブ（ドラッグ制御点＆スプライン描画キャンバス付）および MCP `pro_color_match_and_grade`

### 26. ~~自動 2D 手ぶれ補正 ＆ 平面 4 点コーナーピン射影合成（VFX トラッキング拡張）~~ ✅ 実装済み（v2.1）
- **目的**: 手持ち撮影の微振動を 1 クリックで三脚級の滑らかさに整え、モニター・スマホ・看板などの傾いた平面へ画像・動画を自然な遠近法で貼り込めるようにする。
- **実装内容**:
  - `ve-core` / `ve-render`: 8×8 部分ピボット付きガウス消去法による厳密 $3\times 3$ 射影ホモグラフィ `solve_unit_square_to_quad_homography`＆`apply_corner_pin`（エッジアンチエイリアスフェザー付・`EditCommand::SetCornerPin`）を `RenderGraph` に統合。さらに 4 象限マルチパッチカメラ運動推定 `estimate_global_frame_motion`・前後両方向ゼロ位相平滑化 `analyze_camera_shake`・自動クロップ拡大＋1-Undo キーフレーム生成 `build_stabilize_commands` を実装
  - `ve-app` / `ve-mcp`: 「📹 手ぶれ補正 / 4点コーナーピン」タブ（ブレ軌跡スパークライン＋ドラッグ操作可能な 4 隅射影クワッドキャンバス）および MCP `vfx_stabilize_and_corner_pin`

### 27. ~~3D 空間オーディオ（バイノーラルパンナー）＆ マスタリング DSP スイート~~ ✅ 実装済み（v2.1）
- **目的**: ヘッドホン視聴で奥行きと立体感を生む 3D 空間音響と、放送・配信（ITU-R BS.1770 `-1.0 dBTP`）に厳格準拠した仕上げマスタリングをソフト内で完結させる。
- **実装内容**:
  - `ve-audio` / `ve-core`: Woodworth 球面頭部モデルの ITD 両耳間時間差（端数サンプル補間）・ILD 両耳間レベル差・頭部回折シャドウ LPF・距離減衰・空間初期反射を備える `apply_binaural_spatial_3d`（`"spatial_3d"`）、位相滑らかな 3 バンド独立ダイナミクス `apply_multiband_compressor_3band`（`"multiband_comp"`）、および 4× Catmull-Rom オーバーサンプリング True-Peak 計測 `measure_true_peak_dbtp`＆ブリックウォールリミッター `apply_true_peak_limiter`（`"true_peak_limiter"`）を `apply_audio_effect_chain` に統合
  - `ve-app` / `ve-mcp`: 「🎧 3D空間オーディオ / マスタリング」タブ（360° インタラクティブトップダウンレーダー＋True-Peak/LUFS 放送安全判定）および MCP `spatial_and_master_audio`

### 28. ~~ダイナミック・キネティック字幕 ＆ 多言語字幕ローカライズ切替~~ ✅ 実装済み（v2.1）
- **目的**: Shorts / TikTok / 解説動画の視聴維持率を高めるワード単位のハイライト・ポップ字幕と、グローバル展開向けの多言語 CSV 翻訳＆1-Undo 言語切替を実現する。
- **実装内容**:
  - `ve-core` / `ve-render`: `kinetic_sub` モジュール — 日本語・英語ハイブリッドのワード／文節トークナイザー `tokenize_kinetic_words`、4 種ハイライトモード（`WordPopColor` / `KaraokeSweep` / `ProgressiveReveal` / `KeywordPulse`）による毎フレーム動的 AviUtl2 `<#RRGGBB><sNN>` マークアップ生成 `generate_kinetic_inline_markup`（`RenderGraph` 統合・`EditCommand::SetKineticSubtitle`）、および多言語字幕テーブル抽出・スプレッドシート互換 CSV 入出力・1-Undo 言語一括切替（`extract_localization_table` / `export_localization_csv` / `import_localization_csv` / `build_apply_locale_commands`）
  - `ve-app` / `ve-mcp`: 「💬 キネティック字幕 / 多言語切替」タブ（ライブプレビューバー＆CSV エディタ付）および MCP `kinetic_subtitles_and_localize`（全 **62 MCP ツール**）

---

## ✅ v3.0（実装済み・ワールド＆GPU 完成版）：フル GPU ＆ 3D ワールド ＆ オフライン AI 吹替 ＆ リアルタイム CRDT 共同編集

### 29. ~~フル GPU コンピュートパイプライン（Vulkan / Metal / DX12 リアルタイムノード評価＆4K スコープ）~~ ✅ 実装済み（v3.0）
- **目的**: カラーグレーディング・ビデオスコープ・合成パスを `wgpu` WGSL Compute Shader で高速化し、GPU 非搭載環境でも決定論的にフォールバック実行できるようにする。
- **実装内容**:
  - `ve-render`: `gpu_v30` モジュール — `@compute @workgroup_size(8, 8)` WGSL コンピュートシェーダー `COLOR_GRADE_COMPUTE_WGSL`＆`VIDEO_SCOPES_COMPUTE_WGSL`（`atomicAdd` ヒストグラム）、`naga` 静的検証、`GpuV30Pipeline` ヘッドレスディスパッチ、決定論的 CPU フォールバック `run_gpu_or_cpu_grade_and_scopes`、および 1080p/4K 実測ベンチマーク `benchmark_v30_gpu_pipeline`
  - `ve-app` / `ve-mcp`: v3.0 スタジオ「⚡ GPU コンピュート＆4K」タブおよび MCP `gpu_v30_pipeline`

### 30. ~~3D メッシュ / glTF 2.0 シーン合成 ＆ 3D カメラトラッカー~~ ✅ 実装済み（v3.0）
- **目的**: 平面 3D レイヤーを超え、glTF 2.0 / GLB 3D モデル・3D 立体押し出しテキスト・PBR ライティング＆環境反射・特徴点ベースの 3D カメラ軌跡復元を統合する。
- **実装内容**:
  - `ve-core`: `scene3d` モジュール — Pure-Rust RFC 4648 `base64_decode`、glTF 2.0（`.gltf` Base64 data URI / 外部 `.bin` ＆ `.glb`）パーサ `parse_gltf_or_glb`＆GLB エンコーダ `encode_mesh_to_glb`、プロシージャル 3D キューブ/球体/トーラス/5×7 立体押し出しテキスト、`ItemKind::Mesh3D`＆`EditCommand::SetMesh3D`
  - `ve-render` / `ve-app` / `ve-mcp`: Z バッファ付き PBR 3D ラスタライザ `render_mesh3d_item`（GGX 鏡面＋Schlick Fresnel＋スタジオ環境反射＋`Light3D` 連動＋ワイヤーフレーム）を `RenderGraph`＆プレビューギズモへ統合、視差＋Z ドリー復元の 3D カメラトラッカー `analyze_3d_camera_track`＆`build_3d_camera_track_command`、および MCP `scene_3d_and_camera_track`

### 31. ~~オフライン多言語 AI 吹替 ＆ 音声リップシンク自動生成~~ ✅ 実装済み（v3.0）
- **目的**: 多言語字幕ローカライズ表と連動し、各言語の吹替音声一括生成・音素アライメント・立ち絵リップシンク同期を完全オフライン（クラウド送信ゼロ）で自動化する。
- **実装内容**:
  - `ve-audio` / `ve-core`: `dubbing` モジュール — 日英テキスト→母音音素アライナー `align_text_to_phoneme_segments`、5 話者プリセットの 3 フォルマント共振 48kHz ステレオ音声合成 `synthesize_offline_dubbing_pcm`、字幕切替＋吹替 WAV 配置＋全立ち絵への音素リップシンク一括同期 `build_dubbing_timeline_commands`（`EditCommand::SetItemPhonemes` 1-Undo 対応）
  - `ve-app` / `ve-mcp`: 「🎙 オフライン吹替＆リップシンク」タブ（母音カラープレビュー付）および MCP `offline_ai_dubbing_lipsync`

### 32. ~~リアルタイム P2P / WebRTC ＆ CRDT 同時共同編集（クラウド不要 LAN チーム編集）~~ ✅ 実装済み（v3.0）
- **目的**: Git-Friendly 3-Way マージから一歩進め、Lamport/Vector Clock による Op-Based CRDT とローカル LAN ピア同期で複数人のライブカーソル付き同時共同編集を実現する。
- **実装内容**:
  - `ve-core`: `crdt_sync` モジュール — 決定論的全順序 `(lamport, peer_id, op_id)` による可換・結合・冪等マージ `CrdtSyncLog`、ライブカーソルプレゼンス `PeerCursorState`、トークン認証付き Pure-Rust LAN TCP JSON-Lines 同期 `LanCollabHost`＆`sync_crdt_with_lan_peer`、Delta JSON 入出力
  - `ve-mcp` / `ve-app`: `EditorSession::crdt_log` 共有統合、「🌐 P2P/CRDT 同時共同編集」タブ、および MCP `crdt_realtime_collab`

---

## ✅ v4.0（実装済み・マスタースタジオ版）：プロカラー管理・物理演算・オフライン生成＆放送 QC

### 33. ~~プロ・シネマカラー管理（ACEScg / OpenColorIO v2 パイプライン＆カメラ Log IDT）~~ ✅ 実装済み（v4.0）
- **目的**: シネマカメラの Log 素材（Sony S-Log3 / Panasonic V-Log / ARRI LogC3）から広色域 ACEScg (AP1) ワーキング空間・ガマット圧縮・フィルムトーンマッピング・Display P3 / Rec.2020 ODT までを厳密に一貫管理できるようにする。
- **実装内容**:
  - `ve-core` / `ve-render`: `color_mgmt` モジュール — Rec.709 / ACEScg / Display P3 / Rec.2020 3×3 厳密変換行列、S-Log3 / V-Log / LogC3 EOTF、ACES 1.3 Reference Gamut Compression、ACES Fitted / AgX / Reinhard Extended トーンマッパー、`.ocio` v2 YAML 書き出し `export_ocio_config_yaml`、`Scene::color_management`＆`EditCommand::SetColorManagement` を `RenderGraph` 最終段へ統合
  - `ve-app` / `ve-mcp`: v4.0 マスタースタジオ「🎨 ACEScg / OCIO」タブおよび MCP `aces_color_management`

### 34. ~~決定論的 2D リジッドボディ物理演算エンジン（自動キーフレームベイク）~~ ✅ 実装済み（v4.0）
- **目的**: タイトル落下バウンス・ドミノ連鎖衝突・無重力フローティング・軌道ボテックスなど、手打ちでは膨大な手間がかかる自然な物理アニメーションをワンクリックでキーフレーム化できるようにする。
- **実装内容**:
  - `ve-core`: `physics` モジュール — 60Hz 決定論タイムステップの 2D 剛体シミュレータ `simulate_scene_physics`（重力・床/壁バウンス・摩擦回転・剛体間弾性衝突インパルス・中心引力）、4 種プリセット、および `x`/`y`/`rotation_deg` への 1-Undo ベジェキーフレーム自動ベイク `build_physics_bake_commands`
  - `ve-app` / `ve-mcp`: 2D 軌跡リアルタイム可視化キャンバス付き「🏀 物理演算エンジン」タブおよび MCP `physics_simulate_and_bake`

### 35. ~~オフライン・プロシージャル生成スタジオ（動画背景ジェネレーター ＆ Foley/SFX シンセサイザー）~~ ✅ 実装済み（v4.0）
- **目的**: 外部素材サイトに頼らず、完全オフラインかつロイヤリティフリーで高品質なアニメーション動画背景とトランジション・衝撃・UI・環境効果音をその場で生成＆タイムライン配置できるようにする。
- **実装内容**:
  - `ve-core` / `ve-render`: `generative` / `generative_render` モジュール — `ItemKind::GenerativeBg`＆`EditCommand::SetGenerativeBg` による 6 種の決定論プロシージャル動画背景（オーロラ・シネマ玉ボケ・サイバー 3D グリッド・リキッドマーブル・スターフィールドワープ・アブストラクト波）を `RenderGraph` へ統合
  - `ve-audio`: `foley` モジュール — 6 種プロシージャル Foley/SFX（ウーッシュ・重低音インパクト・UI ポップ・グリッチ電子音・環境雨音・テンションライザー）の 48kHz ステレオ PCM/WAV 合成 `synthesize_foley_sfx_pcm`＆`write_stereo_wav_file`
  - `ve-app` / `ve-mcp`: 「🌌 背景＆Foley SFX」タブおよび MCP `generative_bg_and_foley`

### 36. ~~放送コンプライアンス QC 監査 ＆ 高 CTR サムネイル抽出 ＆ 自己完結型 HTML5 レビュープレイヤー~~ ✅ 実装済み（v4.0）
- **目的**: 納品前の放送・配信基準チェック（True-Peak / LUFS / 光過敏フラッシュ検査）から、YouTube 向け高クリック率ヒーローサムネイル自動選定、クライアント確認用サーバー不要 HTML5 レビュー配布までをワンクリック完結させる。
- **実装内容**:
  - `ve-core` / `ve-render`: `broadcast_qc` モジュール — 4 規格プロファイル（YouTube 1080p / EBU R128 / Shorts 9:16 / シネマ 4K）での ITU-R BS.1770 / BT.1702 QC 監査 `run_broadcast_qc_audit`、鮮鋭度・彩度・コントラスト総合スコアによる `1280×720` ヒーローサムネイル自動抽出 `select_best_thumbnail_frame`、および Base64 フレーム埋込・SMPTE スクラバー・マーカー・コメント・QC バッジ付き単一ファイル HTML5 レビュープレイヤー書き出し `export_portable_web_review_html`
  - `ve-app` / `ve-mcp`: 「📡 放送QC＆HTML5レビュー」タブおよび MCP `broadcast_qc_and_web_export`

---

## ✅ v5.0（実装済み・プロフィニッシング＆リギング版）：2D IK・自動 BGM・速度曲線・シネマ仕上げ＆EDL/FCPXML

### 37. ~~2D スケルトンボーン ＆ 2-Bone IK パペットリギングエンジン~~ ✅ 実装済み（v5.0）
- **目的**: 立ち絵やキャラクターイラストに対し、階層 FK ボーン・2-Bone 解析逆運動学（IK）・髪/リボンの二次バネ揺れによる生き生きとしたアニメーションをソフト単体で付与できるようにする。
- **実装内容**:
  - `ve-core` / `ve-render`: `rigging` / `rig_render` モジュール — 10 ボーン標準ヒューマノイド階層 FK・余弦定理による解析的 2-Bone IK ソルバー `solve_two_bone_ik`・二次バネ遅れ揺れ・4 種モーションプリセット（`IdleBreathe` / `WaveHello` / `NodTalk` / `DanceBounce`）・`ItemKind::RiggedPuppet`＆`EditCommand::SetRig2D` を `RenderGraph` へ統合
  - `ve-app` / `ve-mcp`: ライブスケルトン可視化付き「🦴 2D ボーン＆IK」タブおよび MCP `rig2d_puppet_control`

### 38. ~~オフライン自動プロシージャル BGM コンポーザー（音楽理論・マルチトラック 48kHz WAV ＆ 小節マーカー同期）~~ ✅ 実装済み（v5.0）
- **目的**: 著作権フリー・クラウド不要で、動画のジャンルや尺・テンポにぴったり合ったマルチトラック BGM と音ハメ用小節マーカーを一発生成できるようにする。
- **実装内容**:
  - `ve-audio`: `bgm_composer` モジュール — 6 ジャンル（Lo-Fi チルホップ・アップビートポップ・シネマティック壮大・サイバーシンセウェーブ・爽やかアコースティック・サスペンスパルス）のコード進行・ドラム/ベース/デチューンステレオパッド/メロディ＆エコーを放送安全リミット付き 48kHz ステレオ合成する `compose_bgm_track`
  - `ve-app` / `ve-mcp`: 「🎼 自動BGM作曲」タブ（小節マーカー 1-Undo 同時配置）および MCP `offline_bgm_composer`

### 39. ~~スピードランプ（Time-Remapping 解析積分曲線）＆ 自動シーンカット検出（Scene Edit Detection）~~ ✅ 実装済み（v5.0）
- **目的**: 映画的なバレットタイム・ヒーロー加速などの滑らかな可変速度演出と、書き出し済み長尺映像からの自動ショット境界検出＆自動分割を実現する。
- **実装内容**:
  - `ve-core` / `ve-render`: `speed_ramp` / `rig_render` モジュール — 5 プリセット＆カスタムノットの厳密解析積分タイムリマップ `evaluate_speed_ramp_source_time`（`TimelineItem::speed_ramp`・`EditCommand::SetSpeedRamp`）を `TimelineItem::evaluate_source_time_sec`＆`RenderGraph` へ統合。さらに 64 ビン RGB ヒストグラム χ² 距離＋輝度変化による自動カット検出 `detect_scene_cuts_in_scene` および 1-Undo マーカー＆自動分割コマンド生成 `build_scene_cut_commands`
  - `ve-app` / `ve-mcp`: 速度曲線グラフ付き「⚡ 速度曲線＆カット検出」タブおよび MCP `speed_ramp_and_scene_detect`

### 40. ~~プロ・シネマフィニッシング（35mm ハレーション・アナモルフィックフレア・グレイン・バーンイン）＆ CMX 3600 EDL / FCPXML v1.10 書き出し~~ ✅ 実装済み（v5.0）
- **目的**: 35mm フィルム特有の光学ハレーションやアナモルフィックレンズフレア、代理店確認用 SMPTE バーンイン仕上げ、さらに DaVinci Resolve / Final Cut Pro / Premiere Pro との業界標準タイムライン交換を完結させる。
- **実装内容**:
  - `ve-core` / `ve-render`: `finishing` / `finishing_render` モジュール — 35mm ハレーション・双方向指数ストリーク型アナモルフィック水平フレア・オーガニックグレイン・ビネット・2.39:1/1.85:1/4:3 レターボックス・SMPTE タイムコード＆透かしバーンイン HUD（`apply_cinema_finishing` / `EditCommand::SetCinemaFinishing`）を `RenderGraph` 最終段へ統合。さらに CMX 3600 EDL `export_cmx3600_edl` および Final Cut Pro XML v1.10 `export_fcpxml_v10` を実装
  - `ve-app` / `ve-mcp`: 「🎬 シネマ仕上げ＆EDL」タブおよび MCP `cinema_finishing_and_edl`（全 **74 MCP ツール**）

---

## ✅ v6.0（実装済み・クリエイター Pro スタジオ版）：データチャート・VFX ペイント/消し・ポッドキャスト自動編集・マルチ納品

### 41. ~~データ駆動モーショングラフィックス＆インフォグラフィック・チャートエンジン~~ ✅ 実装済み（v6.0）
- **目的**: 解説・ニュース・ビジネス・ガジェットレビュー動画で頻出する売上推移グラフや割合ドーナツ、KPI カウンターを CSV 貼り付けだけでアニメーション生成できるようにする。
- **実装内容**:
  - `ve-core` / `ve-render`: `data_viz` / `v60_render` モジュール — CSV パーサ `parse_chart_csv`・4 種チャート（`BarChart` / `LineChart` / `DonutChart` / `KpiCounter`）・Cubic Ease-Out 立ち上がりアニメーション＆5×7 ビットマップラベル描画 `render_data_chart`・`ItemKind::DataChart`＆`EditCommand::SetDataChart` を `RenderGraph`（スピードランプ＆プレビューギズモ対応）へ統合
  - `ve-app` / `ve-mcp`: CSV エディタ＆ミニプレビュー付き「📊 #41 チャート」タブおよび MCP `data_chart_motion_graphics`

### 42. ~~非破壊 VFX ペイント ＆ クローンスタンプ / ワイヤー・不要物消し（Inpainting）＆ プライバシー秘匿ぼかし~~ ✅ 実装済み（v6.0）
- **目的**: 写り込んだ電線・マイクブームの消去、手書き矢印の Write-On 演出、ナンバープレートや個人情報の秘匿モザイクを外部 VFX ソフトなしで非破壊に完結させる。
- **実装内容**:
  - `ve-core` / `ve-render`: `vfx_paint` / `v60_render` モジュール — `TimelineItem::vfx_paint`＆`EditCommand::SetVfxPaint`、4 ツール（Write-On アニメーション対応 `BrushGlow`・バイリニア複製 `CloneStamp`・法線＆8 方向クリーン境界補間 `WireEraseInpaint`・局所モザイク平均化 `BlurRedact`）を `RenderGraph` のアイテム後段パス `apply_vfx_paint` へ統合
  - `ve-app` / `ve-mcp`: 正規化ストローク直接描画スケッチパッド付き「🖌 #42 VFXペイント」タブおよび MCP `vfx_paint_and_inpaint`

### 43. ~~マルチトラック・ポッドキャスト＆コラボ実況オート編集エンジン~~ ✅ 実装済み（v6.0）
- **目的**: 複数話者の対談ポッドキャストやコラボ実況において、話している人へのカメラ自動切替と、マイク感度の違う話者同士の音量均一化を 1 クリック自動化する。
- **実装内容**:
  - `ve-audio`: `podcast_studio` モジュール — 50ms ブロック RMS＋無音ゲート＋ギャップ吸収による複数話者ダイアリゼーション `analyze_podcast_speakers`、滑らかな短期 AGC＋True-Peak `-1.0 dBTP` リミッターによる `-16 LUFS` 音声レベラー `apply_podcast_voice_leveler`、および話者マーカー・カメラ不透明度自動切替 Hold キーフレーム・フェーダー補正の 1-Undo コマンド生成 `build_podcast_auto_switch_commands`
  - `ve-app` / `ve-mcp`: 「🎙 #43 ポッドキャスト」タブおよび MCP `podcast_auto_director`

### 44. ~~プロ・マルチプラットフォーム自動リフォーマット＆1 クリック納品バンドルパッケージャー~~ ✅ 実装済み（v6.0）
- **目的**: 1 本のマスタータイムラインから YouTube 本編（16:9）・Shorts/Reels（9:16）・X/Instagram（1:1）・シネマ 4K と、付随する全納品ファイル（SRT・チャプター・サムネイル・EDL・FCPXML・QC レポート・マニフェスト）を 1 クリックで一括生成する。
- **実装内容**:
  - `ve-core` / `ve-mcp` / `ve-app`: `multi_deliver` モジュール — 中央比例リフレーム＆縦動画セーフゾーン字幕自動折り返しを行う `build_reformatted_scene_command`、`DeliveryBundleManifest` ビルダー `build_delivery_manifest`、および派生シーン JSON・媒体別 SRT・YouTube チャプター・`1280×720` 高 CTR サムネイル PNG・CMX 3600 EDL・FCPXML v1.10・放送 QC JSON・`manifest.json` を一括出力する「📦 #44 マルチ納品」タブ＆MCP `multi_platform_packager`（全 **78 MCP ツール**）

---

## ✅ v7.0（実装済み・Unified Studio UX & Core Architecture vNext）：6 スタジオ Hub 統合・`Ctrl+K` パレット・MCP 分割・GPU プール・大規模 NLE 基盤

### 45. ~~役割別 6 スタジオ Hub UX 統合 ＆ `Ctrl+K` コマンドパレット~~ ✅ 実装済み（v7.0）
- **目的**: 現行の 3 空間（メイン編集空間・モーション合成空間・ノード合成空間）の直感性を維持しつつ、マイルストーン増加に伴い肥大化したトップバーのバージョン別ボタン群（`v0.9`〜`v6.0`）を制作ロール別の **6 スタジオ Hub（`Edit` / `VFX & Motion` / `Color` / `Audio` / `AI & Collab` / `Deliver`）** へ機能ゼロ欠落で再編成し、さらに `Ctrl+K`（`Ctrl+Shift+P` 併用可）のファジー検索コマンドパレットから全ツール・全操作へ 1 秒で到達できるようにする。
- **実装内容**:
  - `ve-core`: `studio_hub` モジュール — 6 スタジオ Hub カタログ（`StudioHubId`）、全 48+ コマンド定義 `STUDIO_PALETTE_CATALOG`（日英バイリンガル・ロードマップ番号 `#1`〜`#48`・キーワード・ショートカット付）、最近使ったコマンド（MRU）優先度付きの決定論ファジー検索 `fuzzy_search_commands`、`EditorAction::OpenCommandPalette`
  - `ve-app` / `ve-mcp`: トップバーの 6 スタジオ Hub 切替＆インライン統合ウィンドウ `V70StudioHubState`、`Ctrl+K` モーダルコマンドパレット（上下キー選択・Enter 即実行・Hub/空間自動遷移）、および MCP `studio_hub_and_command_palette` ツール

### 46. ~~内蔵 MCP モジュール分割リファクタリング（ドメイン別サブモジュール整理 ＆ v7.0 ツール拡張）~~ ✅ 実装済み（v7.0）
- **目的**: 12,000 行超に肥大化した `crates/mcp/src/tools.rs` を 6 スタジオ Hub と対応するドメイン別サブモジュールへクリーンに分割し、保守性・コンパイル見通し・AI エージェントからのイントロスペクション性を抜本的に高める。
- **実装内容**:
  - `ve-mcp`: `crates/mcp/src/tools/`（`mod.rs` / `edit_nle.rs` / `vfx_motion.rs` / `color_finishing.rs` / `audio_voice.rs` / `ai_collab.rs` / `deliver_system.rs` / `v70_unified.rs` / `tests.rs`）へ分割し、既存 78 ツールの JSON スキーマ・入出力互換を 100% 維持したまま v7.0 新規 4 ツール（全 **82 MCP ツール**）を追加
  - `ve-mcp` / `ve-app`: ドメイン別ツール集計・キーワード検索・スキーマ健全性検査を提供する `tool_domain_catalog` および MCP `mcp_catalog_introspect` ツール（AI & Collab Hub 内インスペクタ統合）

### 47. ~~GPU-Resident 4K/8K 合成フレームプール ＆ WGSL ブレンド/マスク/色管理高速パス（決定論 CPU フォールバック維持）~~ ✅ 実装済み（v7.0）
- **目的**: 4K (`3840×2160`) / 8K (`7680×4320`) マルチレイヤー合成時のフレームごとのバッファ再確保オーバーヘッドを排除し、ブレンド・トラックマット/フェザーマスク・ACEScg 色管理を WGSL コンピュート高速パスで処理できるようにする。
- **実装内容**:
  - `ve-render`: `gpu_v70` モジュール — 解像度＆フォーマット別バケット管理・VRAM/RAM 予算上限＆LRU 自動 Eviction・再利用ヒット率計測を備える `ResidentFramePool`（`RenderGraph` 統合）、ポータブル IEEE-754 `f16` パック＆64 MiB ストライプ分割で `wgpu` 標準ストレージ上限内でも 4K/8K 動作する `@compute @workgroup_size(8, 8)` シェーダー `FAST_BLEND_MASK_WGSL`＆`FAST_ACES_COLOR_MGMT_WGSL`（`naga` 静的検証済）、ヘッドレス GPU パイプライン `GpuV70FastPipeline`、および GPU 非搭載環境で完全一致する決定論 CPU フォールバック（`execute_v70_blend_mask_or_cpu` / `execute_v70_aces_or_cpu`）
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「⚡ #47 GPU 4K/8K プール＆高速パス」パネルおよび MCP `gpu_v70_frame_pool` ツール

### 48. ~~大規模タイムライン最適化（10,000+ クリップ区間木 $O(\log N)$ 検索）＆ プロキシ⇔原本タイムコード自動コンフォーム ＆ A/B スプリット比較ビュー~~ ✅ 実装済み（v7.0）
- **目的**: 長編映画・大型配信アーカイブの 10,000+ クリップでも再生・スクラブ・範囲検索が遅延しないデータ構造と、オフラインプロキシ編集から 4K/8K カメラ原本への SMPTE タイムコード自動コンフォーム、さらにグレーディング前後の即座な A/B 比較ワイプを実現する。
- **実装内容**:
  - `ve-core` / `ve-render` / `ve-app` / `ve-mcp`: フラット配列型 Augmented Interval Tree `SceneIntervalIndex` / `CachedSceneIntervalIndex`（構築 $O(N \log N)$・時刻刺し `query_at` ＆ ビューポート範囲 `query_range` $O(\log N + K)$、12,000 クリップ上で線形走査との 100% 順序一致検証済）を `RenderGraph`・`TimelineState`・MCP `get_timeline_range` へ統合
  - `ve-core` / `ve-media` / `ve-app`: `ffprobe` からの SMPTE 開始タイムコード／リール名抽出（`MediaProbe.start_timecode` / `reel_name`）、インポート時 `Project::conform_meta` 自動記録、およびリール名正規化＋開始タイムコード差分からクリップ `asset_id` と `source_offset` を 1-Undo で厳密再計算する `plan_timeline_conform` / `build_timeline_conform_command`（`EditCommand::SetAssetConformMeta` / `ConformClipSource`）
  - `ve-core` / `ve-render` / `ve-app` / `ve-mcp`: 垂直・水平・斜めワイプ＆差分強調（未グレーディング Bypass / 静止画フリーズ A / 参照時刻 / 別シーン比較）を描画＆プレビュー分割線直接ドラッグ操作（`Alt+W` トグル対応）できる `AbCompareConfig`（`EditCommand::SetAbCompare`）・`compose_ab_split_linear`・`render_ab_compare_scene`、および MCP `timeline_index_conform_ab` ツール（全 **82 MCP ツール**）＋ゴールデン視覚回帰テスト

---

## ✅ v8.0（実装済み・Pro Cinema VFX, Motion Foundry & Audio Restoration）：平面追跡/ロト・SVG ワープ・シネマ光学・音響修復/Ambisonics

### 49. ~~4 点平面トラッカー（Planar Homography Tracker）＆ エッジ吸着キーフレームロトブラシ~~ ✅ 実装済み（v8.0）
- **目的**: 1 点追尾を超え、カメラ移動やパース変化を伴う看板・スマホ画面への高精度な平面射影追従と、被写体輪郭へ吸い付く半自動ロトスコープ切り抜きを実現する。
- **実装内容**:
  - `ve-core` / `ve-render`: `v80_vfx` / `v80_render` モジュール — 8×8 ガウス消去法による一般四辺形 $3\times 3$ 射影ホモグラフィソルバー `solve_quad_to_quad_homography`、4×4 グリッドパッチ ZNCC＋サブピクセル放物線ピーク＋RANSAC 外れ値除去によるフレーム間平面追跡 `estimate_homography_ransac` / `track_planar_quad_in_scene`、および `pin_tl_x`〜`pin_bl_y` キーフレームを 1-Undo `EditCommand::Batch` へ自動焼き込みする `build_planar_track_corner_pin_command`（`TimelineItem::eval_corner_pin` で `RenderGraph` 毎フレーム評価）
  - `ve-core` / `ve-render`: Sobel エッジ勾配強度マップ `compute_sobel_edge_magnitude`・輪郭頂点エッジ吸着 `snap_roto_vertices_to_edges`・オプティカルフロー時間軸伝播 `propagate_roto_brush_in_scene`・非破壊キーフレームロトマスク `RotoBrushConfig`（`EditCommand::SetRotoBrush`）を `RenderGraph` へ統合
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🎯 4 点平面トラッカー＆ロトブラシ (#49)」タブ（4 隅直接ドラッグ可能キャンバス付）および MCP `planar_track_and_roto_brush` ツール

### 50. ~~SVG `<path>` インポート＆パスモーフィング・Text-on-Path・ディスプレイスメント/グリッドワープ~~ ✅ 実装済み（v8.0）
- **目的**: Illustrator / Inkscape 等のベクターロゴ資産をそのまま取り込み、シェイプ間モーフィング・曲線に沿うタイポグラフィ・流体/旗揺れメッシュワープを Pure Rust で完結させる。
- **実装内容**:
  - `ve-core` / `ve-render`: `motion_foundry` / `v80_render` モジュール — `M/m/L/l/H/h/V/v/C/c/S/s/Q/q/T/t/A/a/Z/z` 全コマンド＆SVG F.6 楕円弧→3 次ベジェ厳密変換に対応する Pure-Rust SVG `<path>` パーサ `parse_svg_path_to_vertices`（6 標準プリセット `SvgShapePreset`）、等弧長リサンプリング＆頂点数正規化パスモーフィング `morph_paths_equal_arclength`（`ItemKind::SvgMorph` / `EditCommand::SetSvgMorph` / `render_svg_morph`）、3 次曲線接線回転追従タイポグラフィ `TextOnPathConfig`（`EditCommand::SetTextOnPath` / `render_text_on_path`）、および Catmull-Rom 4×4 双三次グリッドワープ＋5 プロシージャルプリセット＋自己輝度ディスプレイスメント `WarpDisplaceConfig`（`EditCommand::SetWarpDisplace` / `apply_warp_and_displacement`）を `RenderGraph` へ統合
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「✒ SVG モーフィング＆Text-on-Path＆ワープ (#50)」タブおよび MCP `svg_morph_text_path_and_warp` ツール

### 51. ~~シネマ光学 VFX（擬似深度ボケ Rack Focus・ゴッドレイ・Brown-Conrady レンズ歪み補正＆物理色収差）~~ ✅ 実装済み（v8.0）
- **目的**: 実写シネマレンズ特有のボケ味（玉ボケ・フォーカス送り）、体積光（God Rays）、広角アクションカム等の樽型/糸巻き歪み補正およびスペクトル分散色収差を再現する。
- **実装内容**:
  - `ve-core` / `ve-render`: `v80_vfx` / `v80_render` モジュール — 3 種擬似深度モード（チルトシフト／中央放射／輝度顕著性）＋Fibonacci 多角形絞り羽根（0=真円 / 5〜9 角）玉ボケの Rack Focus、放射状オクルージョンサンプリングによる体積光ゴッドレイ、および Brown-Conrady 放射/接線歪みモデル（$k_1, k_2, p_1, p_2$・自動ズーム補償）＆RGB 波長分散色収差を統合した `OpticalVfxConfig`（4 プリセット `OpticalVfxPreset` / `EditCommand::SetOpticalVfx` / `apply_cinema_optical_vfx`）を `RenderGraph` ポストプロセス段へ統合（A/B Bypass 連動対応）
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🎥 シネマ光学 VFX (#51)」タブおよび MCP `cinema_optical_vfx` ツール

### 52. ~~オーディオ修復（ハム除去/デクリック/適応 De-Reverb）＆ ADR カウント収録 ＆ 5.1 / FOA Ambisonics バス~~ ✅ 実装済み（v8.0）
- **目的**: ロケ収録音の電源ハム（50/60Hz 高調波）・リップノイズ・室内残響のクリーンアップと、映像同期ビジュアルカウントダウン付き ADR アフレコ、さらに劇場 5.1ch / VR 空間音声バスを整備する。
- **実装内容**:
  - `ve-audio` / `ve-core` / `ve-render`: `restoration` / `v80_vfx` / `v80_render` モジュール — 2 段縦続 RBJ ノッチ IIR 50/60Hz 高調波電源ハム除去 `apply_hum_removal`（`hum_remove`）・2 次差分 MAD 外れ値検出＋3 次エルミート補間デクリック `apply_declick`（`declick`）・2 バンド適応後期残響減算 `apply_adaptive_dereverb`（`dereverb`）を `apply_audio_effect` へ統合。さらに 3-2-1 1kHz 同期ビープ合成 `synthesize_adr_preroll_beeps`・タイムラインキュー配置 `build_adr_cue_timeline_commands`・プレビュー 3-2-1 映像ストリーマ HUD `draw_adr_countdown_streamer`（`AdrSessionConfig` / `EditCommand::SetAdrSession`）、および ITU-R BS.775 5.1ch サラウンド（`encode_stereo_to_51_surround` / `downmix_51_to_stereo_itu`）＆1 次 Ambisonics FOA B-Format AmbiX（`W,Y,Z,X` SN3D/ACN 回転＆バイノーラル復号 `encode_stereo_to_foa_ambix` / `rotate_foa_ambix` / `decode_foa_ambix_to_binaural_stereo`）＋マルチチャンネル PCM16 WAV 出力 `write_multichannel_wav_file`（`SpatialBusConfig` / `EditCommand::SetSpatialBus`）
  - `ve-app` / `ve-mcp`: Audio Hub 内「🎙 オーディオ修復・ADR・5.1/FOA 空間バス (#52)」タブ（360° 空間音場レーダー付）、MCP `audio_restoration_adr_spatial_bus`（`v80_cinema_audio` ドメイン・全 **86 MCP ツール**）、およびゴールデン視覚回帰テスト

---

## ✅ v9.0（実装済み・Live Broadcast, VTuber & Hardware Ecosystem）：ライブスイッチャー・VTuber 2D メッシュ/VMC・ハードウェア連携・スマート DAM

### 53. ~~ライブスイッチャー ＆ NLE 同時収録（RTMP / SRT / スティンガー遷移 / `.veproj` 同時生成）~~ ✅ 実装済み（v9.0）
- **目的**: ライブ配信・イベントスイッチングを行いながら、全スイッチング履歴と個別カメラアイソ収録をそのまま `.veproj` タイムラインとして即座に後編集へ引き継げるようにする。
- **実装内容**:
  - `ve-core` / `ve-media` / `ve-render`: `live_switcher` / `ffmpeg` / `v90_render` モジュール — PGM/PVW 2 バスライブスイッチャー `LiveSwitcherConfig`（`EditCommand::SetLiveSwitcher`）、6 種アルファ付きスティンガー遷移コンポジタ `render_live_stinger_transition`＆放送タリー HUD `draw_live_tally_hud`、URL スキーム検証付き FFmpeg サイドカー RTMP/RTMPS/SRT＋ローカル MKV ISO tee 引数ビルダー `build_live_stream_ffmpeg_args`、およびスイッチング履歴をマーカー・遷移・カメラ Hold キーフレームへ 1-Undo 変換＆自己完結 `.veproj` 出力する `build_live_switcher_veproj_commands` / `export_live_session_veproj_json`
  - `ve-app` / `ve-mcp`: Deliver Hub 内「📡 ライブスイッチャー＆NLE 同時収録 (#53)」タブ（PGM 赤／PVW 緑タリーバンク付）および MCP `live_switcher_and_broadcast` ツール

### 54. ~~VTuber 2D 三角メッシュ変形（ブレンドシェイプ）・Verlet 物理揺れ・UDP OSC / VMC 顔トラッキング連携~~ ✅ 実装済み（v9.0）
- **目的**: Live2D ライクな 2D イラストの自由メッシュ変形（目パチ・口変形・顔の傾き XY）と髪・衣装の物理揺れを外部トラッカー（OSC / VMC プロトコル）やタイムラインキーフレームで駆動できるようにする。
- **実装内容**:
  - `ve-core` / `ve-render`: `vtuber_rig` / `v90_render` モジュール — Pure-Rust OSC 1.0 バイナリコーデック `encode_osc_message` / `decode_osc_packet`（`#bundle` 対応）、VMC プロトコル変換 `apply_vmc_osc_message_to_blendshapes`（`/VMC/Ext/Blend/Val`, `/VMC/Ext/Bone/Pos` クォータニオン→オイラー角）、ローカル非ブロッキング UDP 受信機 `VmcUdpReceiver`、2D 三角グリッドメッシュ生成＆擬似 3D ブレンドシェイプ変形 `deform_vtuber_mesh`、距離拘束付き 60Hz 決定論 Verlet 物理チェイン `simulate_verlet_hair_chain`、重み付きアフィンテクスチャラスタライザ `render_vtuber_avatar`（`ItemKind::VtuberAvatar` / `EditCommand::SetVtuberAvatar`・4 内蔵プリセット＋カスタム PNG 対応・`vt_yaw`〜`vt_blink_r` 1-Undo キーフレームベイク `build_vtuber_vmc_bake_command`）
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🦊 VTuber 2D メッシュ＆Verlet＆VMC (#54)」タブおよび MCP `vtuber_mesh_physics_and_vmc` ツール

### 55. ~~OSC / MIDI-over-UDP / Stream Deck WebSocket ハードウェアコントローラー連携~~ ✅ 実装済み（v9.0）
- **目的**: カラーグレーディングホイール・オーディオフェーダー・マルチカム切替・マクロ実行を物理コントローラーやタブレット・Stream Deck からゼロ遅延で操作できるようにする。
- **実装内容**:
  - `ve-core`: `hardware_ctrl` モジュール — Pure-Rust FIPS 180-4 SHA-1 `sha1_digest` ＆ RFC 6455 WebSocket ハンドシェイク／マスク付きテキストフレームコーデック（`compute_websocket_accept` / `encode_ws_text_frame` / `decode_ws_text_frame`）、生 MIDI / RTP-MIDI-over-UDP パーサ `parse_midi_udp_packet`、3 プロトコル統合非ブロッキングローカルサーバー `HardwareBridgeServer`（OSC UDP + MIDI UDP + Stream Deck WebSocket）、4 種プリセット `HardwareControllerPreset`、および `CommandBus` 統合ディスパッチャ `map_hardware_event_to_outcome`（`EditCommand::SetHardwareController`）
  - `ve-app` / `ve-mcp`: AI & Collab Hub 内「🎛 OSC / MIDI / Stream Deck ハードウェア連携 (#55)」タブおよび MCP `hardware_controller_osc_midi_deck` ツール

### 56. ~~ローカル スマート DAM（代表色/BPM/LUFS 索引・類似ショット検索・スマートビン・一括自動再リンク）~~ ✅ 実装済み（v9.0）
- **目的**: 数千本の素材フォルダから「夕景の暖色ショット」「BPM 120 前後の曲」「特定話者のクリップ」を瞬時に検索し、ドライブ移動時もハッシュ＆ファイルサイズで全自動再リンクする。
- **実装内容**:
  - `ve-core`: `smart_dam` モジュール — 先頭 64KiB＋サイズによる FIPS 180-4 SHA-256 指紋算出 `compute_file_head_fingerprint`、5 色ドミナントパレット・暖色度・Sobel エッジ密度・16 次元 L2 正規化視覚特徴ベクトル抽出 `extract_visual_features_from_rgba8`、コサイン類似度検索 `find_similar_shots`、条件式スマートビン `evaluate_smart_bin`（4 標準スマートビン内蔵）、およびリネーム・ドライブ移動後のリンク切れ素材を SHA-256 指紋優先で 1-Undo 一括自動再リンクする `relink_missing_assets_from_dir` / `build_relink_assets_command`（`EditCommand::SetSmartDamIndex` / `RelinkAssets`）
  - `ve-app` / `ve-mcp`: Edit Hub 内「🗂 ローカル スマート DAM (#56)」タブ（5 色スウォッチ表示・類似度ランキング・自動再リンク付）、MCP `smart_dam_search_and_relink`（`v90_broadcast_ecosystem` ドメイン追加・全 **90 MCP ツール**）、およびゴールデン視覚回帰テスト

---

## ✅ v10.0（実装済み・Spatial Computing, Physics Fluids & Autonomous Cinema OS）：360°/空間 3D・流体/クロス物理・BVH リターゲット・分散レンダー＆全 100 MCP

### 57. ~~360° 全天球動画（OverCapture / Tiny Planet / 水平ロック）＆ ステレオスコピック空間 3D ビデオ編集~~ ✅ 実装済み（v10.0）
- **目的**: アクションカム等の Equirectangular 360° 映像からの自由なカメラワーク切り出し（OverCapture）や Tiny Planet 演出、VR ヘッドセット向けの左右視差空間 3D 映像編集を実現する。
- **実装内容**:
  - `ve-core` / `ve-render`: `spatial_video` / `v100_render` モジュール — Equirectangular ⇔ 透視投影（`OverCapture`）/ 逆ステレオ投影（`TinyPlanet`）/ 全天球レビュー（`EquirectangularReview`）逆射影 `project_screen_to_equirect_uv`、ジャイロ時系列サンプルからの指数平滑化水平ロック `evaluate_horizon_locked_euler`、および Side-by-Side / Top-and-Bottom / Red-Cyan アナグリフ / 単眼 L・R 出力対応 `render_spatial_360_and_stereo_pass`（`Scene::spatial_video` / `EditCommand::SetSpatialVideo`）
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🌐 360° 全天球動画＆空間 3D (#57)」タブ、MCP `configure_360_overcapture_and_horizon_lock` / `configure_stereoscopic_spatial_3d`

### 58. ~~決定論 2D Navier-Stokes 流体（煙・炎・インク）＆クロス物理 ＋ 3D シャドウマップ / HDRI IBL~~ ✅ 実装済み（v10.0）
- **目的**: 外部連番素材なしでリアルな煙・炎・インク拡散や布はためきをシード決定論でシミュレーションし、3D シーンにソフトシャドウと HDRI 環境照明を導入する。
- **実装内容**:
  - `ve-core` / `ve-render`: `fluid_cloth` / `v100_render` / `mesh3d_render` モジュール — Jos Stam 安定法ベースの固定タイムステップ 2D オイラー格子流体ソルバー `simulate_fluid_2d_at_time`（移流・暗黙拡散・渦度閉じ込め・圧力ポアソン反復・`ItemKind::FluidSim` / `EditCommand::SetFluidSim`）、構造・せん断・曲げ距離拘束付き PBD クロス物理 `simulate_cloth_pbd_at_time`（`ItemKind::ClothSim` / `EditCommand::SetClothSim`）、および 2 パス直交デプスシャドウマップ（PCF ソフトシャドウ＋地面シャドウキャッチャー）＆ Equirectangular プロシージャル HDRI 拡散/鏡面 IBL `sample_hdri_ibl` / `render_mesh_data_pbr_with_adv`（`Scene::lighting_3d_adv` / `EditCommand::SetLighting3DAdv`）
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🔥 2D 流体・クロス物理＆3D シャドウ/HDRI IBL (#58)」タブ、MCP `add_or_update_fluid_simulation` / `add_or_update_cloth_simulation` / `configure_3d_shadows_and_hdri_ibl`

### 59. ~~BVH / 動画シルエット モーションキャプチャ → 2D / 3D リグ自動リターゲット（足接地ロック付）~~ ✅ 実装済み（v10.0）
- **目的**: オープンな `.bvh` モーションキャプチャ資産や実写全身動画の姿勢推定から、2D パペットリグ（#37）および 3D メッシュボーンへ自然な全身アニメーションを自動転写する。
- **実装内容**:
  - `ve-core`: `mocap_retarget` モジュール — Pure-Rust `.bvh`（`HIERARCHY` / `MOTION`）パーサ `parse_bvh`＆3D 順運動学 `evaluate_bvh_world_joints`、動画シルエット RGBA8 からの 7 関節 2D 骨格推定 `extract_silhouette_pose_from_rgba8`、ボーン長比率スケーリング＋足滑り防止 Foot Skate Locking IK リターゲット `retarget_bvh_to_rig2d` / `retarget_silhouette_sequence_to_rig2d`、および 1-Undo キーフレームベイク `build_mocap_retarget_bake_commands`
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🏃 BVH / シルエットモキャップ＆足接地リターゲット (#59)」タブ、MCP `import_bvh_mocap_and_retarget` / `extract_silhouette_mocap_pose`

### 60. ~~LAN 分散レンダーファーム ＆ 自律 AI シネマプロデューサー（台本→絵コンテ・A/B 自動編集・視聴維持率予測・全 100 MCP ツール）~~ ✅ 実装済み（v10.0）
- **目的**: 複数 PC へのフレーム区間分割レンダリングで長尺 4K/8K 書き出しを線形スケールさせ、台本から絵コンテ・複数バリエーション自動編集・視聴維持率ヒートマップ診断までを **全 100 MCP ツール** で完結させる。
- **実装内容**:
  - `ve-core`: `cinema_os` モジュール — Pure-Rust RFC 2104 `hmac_sha256_hex`（RFC 4231 検証済）、重み比例チャンク分割＆署名検証 `plan_render_farm_chunks` / `verify_chunk_hmac`、非ブロッキングローカル HTTP/1.1 コーディネータ `RenderFarmCoordinatorServer`、FFmpeg 無劣化 concat マニフェスト `build_farm_concat_manifest`（`Project::render_farm` / `EditCommand::SetRenderFarm`）、台本→絵コンテ構造解析＆プレイアブルアニマティック 1-Undo 自動構築 `parse_script_to_storyboard` / `build_storyboard_animatic_commands`、秒別視聴維持率カーブ予測＆離脱リスク診断 `analyze_viewer_retention`、および A/B 自動編集バリアント生成 `build_ab_edit_variant_command`
  - `ve-app` / `ve-mcp`: AI & Collab Hub 内「🎬 自律 AI シネマプロデューサー (#60)」タブ・Deliver Hub 内「🖥 LAN 分散レンダーファーム (#60)」タブ、MCP `manage_lan_render_farm` / `produce_storyboard_animatic_from_script` / `predict_retention_and_generate_ab_variants`（第 10 ドメイン `v100_spatial_cinema_os` 追加・**全 100 MCP ツール完全達成**）、およびゴールデン視覚回帰テスト `golden_v100_spatial_360_fluid_cloth_ibl_and_mocap_determinism`

---

## ✅ v11.0（実装済み・Zero-Copy GPU Engine, Real-Time 8K & Native Studio Performance）：ゼロコピー GPU グラフ・適応 8K 再生・FastBin 軽量化・プロファイラ HUD

> Pure Rust・ゼロ `unsafe`・新規外部クレート追加ゼロ・完全オフライン完結・MIT OR Apache-2.0 を堅持して全 4 項目（#61〜#64）を実装完了。

### 61. ~~完全ゼロコピー GPU レンダリンググラフ（VRAM 常駐テクスチャ合成 ＆ WGSL 全パス連結）~~ ✅ 実装済み（v11.0）
- **目的**: CPU 側でのフルフレーム合成→毎フレーム PCIe 転送というボトルネックを根本解消し、4K 60fps / 8K 30fps の多レイヤー・カラーグレーディング・光学 VFX・360°・2D 流体移流を VRAM 常駐バッファのまま 1 コマンドバッファで連結実行する。
- **実装内容**:
  - `ve-core`: `perf_engine` モジュール — `GpuRenderGraphConfig` / `GpuGraphPassKind` / `GpuGraphExecutionPlan` / `build_gpu_render_graph_plan`（VRAM 見積り・PCIe 転送削減試算・8K タイリング判定・`Scene::gpu_graph` / `EditCommand::SetGpuRenderGraph`）。
  - `ve-render`: `gpu_v110` モジュール — 第 9 本目の組み込み WGSL Compute `ZERO_COPY_COMPOSITE_GRADE_WGSL`（IEEE-754 f16 ビットキャスト）＋`GpuZeroCopyRenderGraph`（1 コマンドバッファ内で合成・グレーディング→`SPATIAL_360_EQUIRECT_WGSL` を中間 CPU リードバック 0 回で連続ディスパッチ）＋決定論 CPU リファレンス `execute_zero_copy_gpu_graph_or_cpu` ＋全 9 WGSL シェーダー Naga 一括検証。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「⚡ ゼロコピー GPU グラフ (#61)」タブ、MCP `configure_gpu_render_graph` ツール。

### 62. ~~適応解像度プロキシ自動切替 ＆ スマートバックグラウンド事前レンダリングスケジューラ~~ ✅ 実装済み（v11.0）
- **目的**: 高負荷エフェクト（ボケ・流体・3D シャドウ等）が重なる区間でも、再生フレームドロップをゼロに近づけ、アイドル時間を使って重い区間だけを自動で先読みキャッシュ化する。
- **実装内容**:
  - `ve-core`: `AdaptivePlaybackConfig` / `AdaptiveScaleState`（EMA 指数移動平均＋ヒステリシス 3 連続超過で 1/1→1/2→1/4 縮小・6 連続余裕で復帰・再生停止時 1/1 即復帰・`Project::adaptive_playback` / `EditCommand::SetAdaptivePlayback`）および 1 秒刻み複雑度ホットスポット解析 `plan_smart_prerender_schedule`。
  - `ve-app` / `ve-mcp`: `EditorApp` プレビュー描画ループへのリアルタイム適応スケーリング統合、Edit Hub 内「🎯 適応解像度 8K＆スマート先読み (#62)」タブ、MCP `manage_adaptive_playback_and_prerender` ツール。

### 63. ~~大規模プロジェクト超軽量化アーキテクチャ（構造共有差分・高速バイナリスナップショット・メモリ監査＆コンパクション）~~ ✅ 実装済み（v11.0）
- **目的**: 数時間尺・10,000+ クリップ・数千アセット規模の案件でも、起動時間・保存時間・Undo メモリ使用量を最小限に抑える。
- **実装内容**:
  - `ve-core`: Pure-Rust RLE 圧縮＋FIPS 180-4 SHA-256 整合性検証付きバイナリスナップショット `VEFAST11`（`encode_project_fastbin` / `decode_project_fastbin` / `save_project_fastbin_to_folder` / `load_project_fastbin_from_folder` → `cache/project.fastbin`）、レイヤー単位構造共有差分 `compute_structural_layer_diff`、参照グラフ・Undo `Arc` 共有率・キャッシュ容量一括監査 `audit_project_memory`、および 1-Undo 未使用アセット＆キャッシュ整理 `compact_project_and_caches`。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「💾 超軽量 FastBin＆メモリ監査 (#63)」タブ、MCP `audit_and_compact_project_memory` ツール。

### 64. ~~リアルタイム・パフォーマンスプロファイラ HUD ＆ 自動ボトルネック診断~~ ✅ 実装済み（v11.0）
- **目的**: 「どのレイヤー／どのエフェクトが重いか」「RAM / VRAM / SSD キャッシュをどれだけ消費しているか」をリアルタイム可視化し、ワンクリックまたは AI 経由で最適化できるようにする。
- **実装内容**:
  - `ve-core` / `ve-render`: `ProfilerHudConfig` / `FrameProfileReport` / `RollingProfilerHistory`（直近 120 フレーム平均・p95・p99・推定 FPS・予算超過率）・`RenderGraph::render_project_scene_profiled`（パス別マイクロ秒実測＋キャッシュ統計収集）・Pure-Rust ダークガラス HUD オーバーレイ `draw_profiler_hud_overlay`（予算ゲージ・`GPU DIRECT` バッジ・`1/N` ドット・パス比率フレームグラフバー）、自動ボトルネック診断 `diagnose_timeline_bottlenecks` ＆ 1-Undo 非破壊最適化 `build_auto_optimize_scene_commands`。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「📈 プロファイラ HUD＆自動診断 (#64)」タブ（ミニフレームグラフ＋1-Undo 最適化ボタン）、MCP `profile_timeline_bottlenecks` ツール（第 11 ドメイン `v110_performance_gpu`・**全 104 MCP ツール / 11 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v110_zero_copy_gpu_graph_adaptive_fastbin_and_profiler_hud`。

---

## ✅ v12.0（実装済み・Cinema Color Science, HDR Mastering, Pro DAW & Typography 2.0）：HDR 4000nit・パワーウィンドウ・DAW 位相ボコーダー・縦書き/ルビ

### 65. ~~HDR マスタリング完成（HLG / PQ 1000–4000nit トーンマッピング・MaxCLL/MaxFALL 計測・Dolby Vision 互換 XML）~~ ✅ 実装済み（v12.0）
- **目的**: 映画・Netflix / YouTube HDR 納品基準を満たす完全な HDR マスタリングワークフローをオフライン完結で提供する。
- **実装内容**:
  - `ve-core` / `ve-render`: ST 2084 PQ（`linear_nits_to_pq_st2084` / `pq_st2084_to_linear_nits`）＆ ARIB STD-B67 HLG（`linear_to_hlg_arib_b67` / `hlg_arib_b67_to_linear`）厳密実装、ハイライトロールオフ `tonemap_hdr_nits_to_target`、全フレーム輝度統計（MaxCLL / MaxFALL `analyze_hdr_luminance_from_linear_rgb`）＆ Nit キャリブレーション済み HDR Waveform `compute_hdr_nit_waveform`、FFmpeg HDR10/HLG メタデータ引数生成 `build_ffmpeg_hdr_mastering_args`、SDR トリムパス同時プレビュー、Dolby Vision CMv4.0 互換メタデータ XML 書き出し `export_dolby_vision_compatible_xml`、および第 10 本目の組み込み WGSL シェーダー `HDR_COLOR_WARPER_WGSL`（Naga 検証済・`Scene::hdr_mastering` / `EditCommand::SetHdrMastering`）。
  - `ve-app` / `ve-mcp`: Color Hub 内「🌈 HDR マスタリング＆Nit Waveform (#65)」タブ、MCP `master_hdr_and_analyze_cll` ツール。

### 66. ~~プロ・カラリスト専用ツール群（トラッキング連動パワーウィンドウ・カラーワーパー・フィルムプリント 2383 物理モデル）~~ ✅ 実装済み（v12.0）
- **目的**: DaVinci Resolve クラスの局所色補正（被写体だけ明るくする、空の色相だけを繊細に曲げる、銀塩プリントの階調とハレーションを再現する）を完全非破壊で実現する。
- **実装内容**:
  - `ve-core` / `ve-render`: 対象アイテムのキーフレーム/位置変位へ自動追従する楕円・多角形・線形グラデーション Power Window（内側/外側独立露出・彩度・色温度 `PowerWindowGrade` / `evaluate_power_window_mask`）、6×6 2D 色度メッシュ双線形補間カラーワーパー `ColorWarperGrid`（4 プリセット付）、および H&D 特性曲線＋色素クロストーク行列ベースの Kodak 2383 (D65/D55) / Fuji 3513 (D65) 銀塩フィルムプリントエミュレーション `apply_film_print_stock_rgb` を `RenderGraph`（`ProColorist` パス・`Scene::pro_colorist` / `EditCommand::SetProColorist`）へ統合。
  - `ve-app` / `ve-mcp`: Color Hub 内「🎨 Power Window・カラーワーパー・2383 フィルム (#66)」タブ（6×6 色度ウェブキャンバス付）、MCP `grade_power_window_and_color_warper` ツール。

### 67. ~~統合プロ DAW ミキサー ＆ ノンリニア音声編集（8 バンド視覚 EQ・Phase Vocoder タイムストレッチ/ピッチシフト・STEM/AAF 交換）~~ ✅ 実装済み（v12.0）
- **目的**: 映像編集ソフト内の音声編集を本格的な DAW 水準へ引き上げ、声の高さや尺を劣化なく調整し、外部 MA スタジオともマルチトラック交換できるようにする。
- **実装内容**:
  - `ve-core` / `ve-audio`: Pure-Rust Radix-2 FFT/IFFT ＆ リアルタイム対数 FFT スペクトラムアナライザ `compute_fft_spectrum_db`、RBJ 双二次 8 バンドパラメトリック EQ（`apply_parametric_eq_8` / `compute_eq_frequency_response_db`）、STFT 位相ボコーダー（Phase Vocoder）ピッチ維持タイムストレッチ＆フォルマント保護ピッチシフト `phase_vocoder_time_stretch_mono` / `process_phase_vocoder_pcm`、ソフトニーサイドチェインコンプレッサー `apply_sidechain_compressor`、`AudioGraph` DSP 追加、および Pro Tools / Audition 互換マルチトラック STEM WAV＋AAF JSON/XML マニフェスト一括書き出し `export_project_stems_and_aaf`（`Scene::pro_daw` / `EditCommand::SetProDaw`）。
  - `ve-app` / `ve-mcp`: Audio Hub 内「🎚 統合プロ DAW ミキサー（8-Band EQ・Phase Vocoder・STEM/AAF）(#67)」タブ（視覚 EQ カーブ＋FFT 重畳キャンバス付）、MCP `pro_daw_stretch_eq_and_stems` ツール。

### 68. ~~高度タイポグラフィ ＆ モーショングラフィックス 2.0（縦書き/ルビ完全組版・シェイプリピーター・3D ベベル押し出しタイトル）~~ ✅ 実装済み（v12.0）
- **目的**: 日本語映像制作（映画エンドロール・アニメ/解説テロップ・MV リリック）で需要の極めて高い**縦書き組版・ルビ（ふりがな）・禁則処理**と、AE 定番のシェイプリピーター＆3D ベベルタイトルを実現する。
- **実装内容**:
  - `ve-core` / `ve-render`: 日本語縦書きレイアウトエンジン `layout_vertical_ruby_columns` / `render_vertical_ruby_text`（右→左列組版・縦中横・90° 約物回転・JIS X 4051 行頭/行末禁則処理・`<rb>漢字<rt>かんじ</rt></rb>` ＆ `｜漢字《かんじ》` ルビ自動配置、`TimelineItem::vertical_typography` / `EditCommand::SetVerticalTypography`）、`VectorShape` プロシージャル幾何学リピーター `evaluate_shape_repeater_instances` / `render_vector_shape_with_repeater`（Linear / Radial / Grid / Spiral＋遅延出現アニメ、`TimelineItem::shape_repeater` / `EditCommand::SetShapeRepeater`）、および `Mesh3D` 多段面取りベベル付き 3D 押し出しジェネレータ `build_beveled_3d_text_mesh`（`bevel_size` / `bevel_segments`）。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「✒ 縦書きルビ・幾何学リピーター・3D ベベル文字 (#68)」タブ、MCP `create_vertical_ruby_text_and_repeater` ツール（第 12 ドメイン `v120_hdr_daw_typography`・**全 108 MCP ツール / 12 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v120_hdr_color_warper_vertical_ruby_repeater_and_bevel`。

---

## ✅ v13.0（実装済み・Next-Gen 3D Cinema, Volumetric VFX & Procedural Simulation）：3D スキニング・ビジュアル WGSL エディタ・破壊物理・EXR 16-bit

> Pure Rust・ゼロ `unsafe`・新規外部クレート追加ゼロ・完全オフライン完結・MIT OR Apache-2.0 を堅持して全 4 項目（#69〜#72）を実装完了。

### 69. ~~スケルタル 3D キャラクターアニメーション ＆ glTF / VRM スキニング再生（LBS ＋ モーフターゲット表情制御）~~ ✅ 実装済み（v13.0）
- **目的**: #30 glTF 2.0・#54 VMC 顔トラッキング・#59 BVH モキャップを完全統合し、ボーンウェイト付き 3D キャラクター（glTF / VRM）をタイムライン上で直接アニメーション・リアルタイム駆動できるようにする。
- **実装内容**:
  - `ve-core` / `ve-render`: `v130_cinema3d` / `v130_render` モジュール — 標準 12 ボーンヒューマノイド＋6 種 VRM 表情モーフ生成器 `build_humanoid_skinned_mesh`、glTF 2.0 / `.glb` / `.vrm` の `skins` / `JOINTS_0` / `WEIGHTS_0` / `targets` パーサ `parse_gltf_or_vrm_skinned` ＆ GLB エンコーダ `encode_skinned_mesh_to_glb`、階層 FK＋4-Bone Linear Blend Skinning (LBS)＋表情モーフ評価器 `evaluate_skinned_mesh_lbs`、#59 BVH ＆ #54 VMC リターゲット `retarget_bvh_and_vmc_to_skinned_3d`、および PCF シャドウマップ＆HDRI IBL 対応 PBR 描画 `render_skinned_character_3d`（`ItemKind::SkinnedCharacter3D` / `EditCommand::SetSkinnedCharacter3D`）。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🦴 #69 スケルタル 3D キャラクター」タブ、MCP `animate_skinned_3d_character` ツール。

### 70. ~~3D ボリューメトリック VFX ＆ ノードベース・ビジュアル WGSL シェーダーエディタ~~ ✅ 実装済み（v13.0）
- **目的**: コードを書かずにノード接続だけでオリジナル GPU シェーダー（水彩・CRT・エネルギーシールド・ボリューメトリック霧/雲/レーザー）を作成・即時プレビューできるようにする。
- **実装内容**:
  - `ve-core` / `ve-render`: Henyey-Greenstein 前方散乱付きレイマーチング霧・積雲・3D レーザー光カーテン・ミスティックオーラ `VolumetricVfxConfig` / `apply_volumetric_vfx_pass`（`Scene::volumetric_vfx` / `EditCommand::SetVolumetricVfx`）、5 プリセット＆任意 DAG → WGSL 自動コード生成器 `compile_visual_shader_graph_to_wgsl`＋`naga` 静的検証 `compile_and_validate_visual_shader_graph`＋決定論 CPU ライブ評価 `apply_visual_shader_graph_pass`（`Scene::visual_shader_graph` / `EditCommand::SetVisualShaderGraph`）、および第 11 本目の組み込み WGSL シェーダー `VOLUMETRIC_RELIGHT_V130_WGSL`（全 11 本 Naga 一括静的検証済）。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🌫 #70 3D ボリューメトリック＆ビジュアル WGSL エディタ」タブ（ミニノード図・生成 WGSL プレビュー・`shaders/*.wgsl` ホットリロード保存付）、MCP `build_visual_wgsl_shader_graph` ツール。

### 71. ~~Voronoi 破砕（3D/2D 破壊シミュレーション）＆ 流体-剛体・クロス連成物理エンジン~~ ✅ 実装済み（v13.0）
- **目的**: タイトルやオブジェクトが衝撃で砕け散る演出や、2D 流体（炎・煙・爆風）の速度場がパーティクルやクロス布をリアルに吹き飛ばすプロシージャル VFX をシード決定論で実現する。
- **実装内容**:
  - `ve-core` / `ve-render`: Sutherland-Hodgman 半平面クリップによる厳密凸多角形 Voronoi 分割 `generate_voronoi_cells_2d`、60Hz 決定論剛体飛散＆床バウンス＆#58 Navier-Stokes 速度場 `(u, v)` 外力連成 `simulate_voronoi_fracture_at_time`、流体→PBD クロス連成 `couple_cloth_config_with_fluid`、1-Undo 衝撃キーフレームベイク `build_fracture_bake_keyframes_command`、および疑似 3D 厚み＋破断面ヒートグロー描画 `render_voronoi_fracture_item`（`ItemKind::VoronoiFracture` / `EditCommand::SetVoronoiFracture` / `Scene::fluid_coupling` / `EditCommand::SetFluidCoupling`）。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「💥 #71 Voronoi 破砕＆流体連成物理」タブ、MCP `simulate_voronoi_fracture_and_coupled_physics` ツール。

### 72. ~~フォトリアル・カメラ合成（深度/法線マップ駆動 3D リライティング ＆ OpenEXR 互換 16-bit Multi-Channel 入出力）~~ ✅ 実装済み（v13.0）
- **目的**: 3D CG レンダリング素材（Blender 等からの Beauty / Z-Depth / Normal / Alpha 連番）を取り込み、2D 合成段階からライト角度や被写界深度・霧・影を再構成できるハイエンド VFX パイプラインを完成させる。
- **実装内容**:
  - `ve-core` / `ve-render`: Pure-Rust IEEE-754 binary16 エンコード/デコード＋Predictor/Reorder/PackBits RLE 圧縮対応の OpenEXR 2.0 互換 16-bit Multi-Channel（`A/B/G/N.x/N.y/N.z/R/Z`）入出力 `encode_openexr_half_multichannel` / `decode_openexr_half_multichannel`、マルチライト 3D ポストリライティング＋Z-Depth 深度ボケ＆深度フォグ `apply_photo_relight_pass`（`Scene::photo_relight` / `EditCommand::SetPhotoRelight`）、およびノード合成空間への `CompositeNodeKind::ExrChannelExtract` / `CompositeNodeKind::Relight3D` ノード統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「💡 #72 OpenEXR 16-bit＆3D リライティング」タブ＆ノード合成空間 EXR/Relight3D ノード追加・インスペクタ、MCP `composite_exr_multichannel_and_relight` ツール（第 13 ドメイン `v130_cinema3d_vfx`・**全 112 MCP ツール / 13 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v130_skinned_3d_volumetric_voronoi_and_exr_relight`。

---

## ✅ v14.0（実装済み・Open Ecosystem, Autonomous Production Studio & Enterprise Scale）：ブランドシステム・スタイル学習 120 MCP・WASM v2・長期運用 ＆ WCAG AAA

> Pure Rust・ゼロ `unsafe`・新規外部クレート追加ゼロ・完全オフライン完結・MIT OR Apache-2.0 を堅持して最終 4 項目（#73〜#76）を実装完了し、**ロードマップ全 76 項目 100% 達成**。

### 73. ~~マルチプロジェクト・シリーズ制作管理 ＆ ブランドデザインシステム（共有トークン ＆ 一括切替）~~ ✅ 実装済み（v14.0）
- **目的**: YouTube チャンネル・番組・企業動画シリーズなど数十本のプロジェクト間で、ブランドカラー・フォント・テロップ枠・OP/ED テンプレート・効果音ライブラリを一元管理し、ブランド刷新を全案件へ自動反映できるようにする。
- **実装内容**:
  - `ve-core`: `v140_ecosystem` モジュール — 4 種ビルトインプリセット（`CyberTech` / `EditorialCinema` / `PopCreator` / `CorporateClean`）付きセマンティックトークン `BrandTokenSet` / `BrandDesignSystem`（SHA-256 トークン指紋付）、非破壊差分プレビュー `preview_brand_system_diff`、1-Undo 一括反映 `build_apply_brand_system_command`、複数 `.veproj` フォルダ一括同期 `sync_brand_system_to_workspace_dir`、およびシリーズ整合性監査 `audit_series_workspace_consistency`（`Project::brand_system` / `EditCommand::SetBrandDesignSystem`）。
  - `ve-app` / `ve-mcp`: AI & Collab Hub 内「🏷 #73 マルチプロジェクト・シリーズ管理＆ブランドデザインシステム」タブ、MCP `manage_brand_design_system` ＆ `manage_series_workspace` ツール。

### 74. ~~エージェント・スウォーム編集スタジオ（MCP vNext：編集スタイルローカル学習・視覚差分検証ループ・全 120 MCP ツール）~~ ✅ 実装済み（v14.0）
- **目的**: AI アシスタントが「クリエイター本人の編集クセ（平均カット尺・間の取り方・テロップ頻度・好み配色）」をローカル統計から学習し、視覚差分検証を回しながら自律的に仕上げ精度を高められるようにする。
- **実装内容**:
  - `ve-core` / `ve-render`: 過去 `.veproj` 群から平均カット尺・標準偏差・ギャップ・テロップ密度・8 ビン色相ヒストグラム・テンポ類型を完全オフライン学習する `EditingStyleProfile` / `learn_editing_style_from_projects`（`Project::style_profile` / `EditCommand::SetEditingStyleProfile`）、構造化タイムラインクエリ DSL `evaluate_timeline_query_dsl`（`kind:` / `layer:` / `dur>` / `t>=` / `text~` / `has:` / `gap>`）、および 8×8 ブロック RGB 3 チャンネル平均 SSIM・PSNR (dB)・Sobel エッジ変化率による自律視覚差分検証 `evaluate_visual_diff`。
  - `ve-app` / `ve-mcp`: AI & Collab Hub 内「🧠 #74 スウォーム AI 編集スタイル学習＆DSL/SSIM 視覚検証」タブ、MCP `learn_editing_style_profile` / `query_timeline_dsl` / `run_visual_diff_verify_loop` ツール（第 14 ドメイン `v140_ecosystem_enterprise`・**全 120 MCP ツール / 14 ドメイン**）。

### 75. ~~プラグインエコシステム v2（WASM コンポーネント拡張・カスタム UI/ジェネレータ/音声 DSP プラグイン ＆ パッケージ管理）~~ ✅ 実装済み（v14.0）
- **目的**: #9 WASM サンドボックスを映像フィルタだけでなく、プロシージャルジェネレータ・トランジション・オーディオ DSP・宣言的インスペクタ UI パネル定義まで拡張し、安全で活発な OSS プラグインコミュニティ基盤を確立する。
- **実装内容**:
  - `ve-plugin-api`: `ecosystem_v2` モジュール — 宣言的 UI スキーマ `DeclarativeUiSchema` / `DeclarativeUiControl`（Slider / ColorRgba / CurvePoints / Dropdown / Toggle / TextInput）、サンドボックス WASM 1.0 音声ブロック DSP ABI `WasmAudioDspPlugin`（`process_audio_block`）＆サンプルバイナリ `build_sample_wasm_audio_gain_clip`、映像トランジション ABI `WasmTransitionPlugin`（`process_transition`）＆サンプルバイナリ `build_sample_wasm_transition_crossfade`、ジェネレータ `generate_v2_plugin_lower_third_items`、SemVer 依存グラフ解決 `resolve_package_dependencies`、および SHA-256 署名検証＋ロックファイル出力付き `OfflinePackageManagerV2`（公式 4 パッケージビルトイン）。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「🧩 #75 プラグインエコシステム v2」タブ（宣言的 UI 自動プレビュー＋サンドボックス実機検証ボタン付）、MCP `manage_wasm_ecosystem_v2` ツール。

### 76. ~~エンタープライズ品質 ＆ 長期運用基盤（全バージョンマイグレーション保証・自動 SSIM/LUFS 性能回帰 CI・アクセシビリティ WCAG AAA）~~ ✅ 実装済み（v14.0）
- **目的**: 何年も前に作成したプロジェクト資産が将来のバージョンでも確実に開き・同じ見た目/音で書き出せる長期信頼性と、誰でも快適に操作できるアクセシビリティを保証する。
- **実装内容**:
  - `ve-core` / `ve-render` / `.github/workflows/ci.yml`: `v0.1`〜`v14.0` 全 11 代表バージョン `.veproj` 互換テスト `verify_all_schema_migrations`、決定論 SSIM/PSNR・描画時間・推定メモリ・LUFS・WCAG AAA を一括判定する回帰スイート `run_enterprise_regression_suite` ＆専用 CI ゲート `enterprise_v140_regression_gate`（Ubuntu / Windows 両ジョブへ統合）、WCAG 2.1 AAA (7:1 / 4.5:1) コントラスト監査 `audit_scene_wcag_aaa` ＆ 1-Undo 自動修正 `build_wcag_aaa_autofix_commands`、Viénot/Brettel 色覚多様性シミュレーション（P/D/T/A 型）＆コントラスト警告ヒートマップ `apply_cvd_simulation_pass`（第 12 本目 WGSL シェーダー `ACCESSIBILITY_CVD_V140_WGSL`・Naga 検証済）、および WAI-ARIA スクリーンリーダーマニフェスト出力 `export_screen_reader_manifest`。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「🏛 #76 エンタープライズ品質保証＆アクセシビリティ WCAG AAA」タブ、MCP `run_enterprise_migration_and_regression_gate` / `configure_accessibility_wcag_aaa` ツール、およびゴールデン視覚回帰テスト `golden_v140_brand_cvd_wcag_and_wasm_v2`。

---

## ✅ v15.0（実装済み）：Hyper-Real GPU Engine, 3D Gaussian Splatting & Spatial Atmos Audio（#77〜#80）

### 77. ~~リアルタイム GPU プレビュー直結 ＆ スワップチェーン最適化~~ ✅ 実装済み（v15.0）
- **目的**: プレビュー描画における GPU→CPU→GPU の無駄なリードバックを撤廃し、4K/8K 編集時のフレームペーシング安定性と HDR パススルー表示を実現する。
- **実装内容**:
  - `ve-core` / `ve-render`: `v150_hyperreal` / `v150_render` モジュール — `DirectZeroCopy` / `TripleBufferedF16` / `CpuFallback` 切替・Mailbox VSync・HDR10 PQ パススルー設定 `GpuSurfacePresentConfig`（`Project::gpu_surface` / `EditCommand::SetGpuSurfacePresent`）、PCIe/DMA 転送削減率理論算出 `compute_surface_dma_savings`、第 13 本目の組み込み WGSL Compute シェーダー `GPU_SURFACE_PRESENT_V150_WGSL`（Rgba16Float Linear → sRGB / PQ ST.2084 ODT ＆ ペーシング HUD バー・全 13 本 Naga 静的検証済）、決定論 CPU リファレンス `apply_gpu_surface_present_cpu`、および 4K/8K フレームペーシング実測 `benchmark_gpu_surface_present`。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「⚡ GPU プレビュー直結スワップチェーン最適化 (#77)」タブ、MCP `configure_gpu_surface_present` ツール。

### 78. ~~マルチスレッド非同期フィルムストリップサムネイル ＆ ズーム連動マルチ解像度波形ピラミッド~~ ✅ 実装済み（v15.0）
- **目的**: 大規模タイムラインのスクロールや急速ズーム時でも、映像フィルムストリップと音声波形が一切カクつかず $O(1)$ で鮮明に表示されるネイティブ級の軽快さを実現する。
- **実装内容**:
  - `ve-core` / `ve-render`: `MediaThumbnailWaveformConfig`（`Project::media_pyramid` / `EditCommand::SetMediaPyramidConfig`）、1× / 4× / 16× / 64× の 4 段階ミップを親集約で構築しズーム倍率（`px_per_sec`）に応じて最適レベルを $O(1)$ 選択する `MultiResWaveformPyramid` / `build_multires_waveform_pyramid` / `query_for_zoom`、および `std::thread::scope` 並列ワーカーでタイムラインサムネイルと SHA-256 コンテンツハッシュ・平均 RGB を非同期生成する `generate_filmstrip_thumbnails_parallel`。
  - `ve-app` / `ve-mcp`: Edit Hub 内「🎞 非同期フィルムストリップ＆4 段階マルチ解像度波形ピラミッド (#78)」タブ、MCP `build_multires_waveform_and_filmstrip` ツール。

### 79. ~~3D ガウシアンスプラッティング（3DGS `.ply`）＆ 簡易 NeRF ボリューム合成~~ ✅ 実装済み（v15.0）
- **目的**: スマホ撮影やスキャンデータ由来の 3D ガウシアンスプラッティング（`.ply`）やニューラル放射輝度場（NeRF）を、外部 3D ソフト不要でタイムライン上のカメラワーク・実写クリップと直接合成できるようにする。
- **実装内容**:
  - `ve-core` / `ve-render`: `ItemKind::GaussianSplat3D` / `GaussianSplat3DConfig`（`EditCommand::SetGaussianSplat3D`）、ASCII ＆ `binary_little_endian` 両対応の 3DGS `.ply` パーサ＆ASCII エンコーダ `parse_3dgs_ply` / `encode_3dgs_ply_ascii`、4 種ビルトインプロシージャルシーン（`StudioTurntableGem` / `NeonCyberStreet` / `FloatingBotanicals` / `NeuralCloudNerf`）、EWA 楕円体 2D 共分散射影＋深度ソート α 合成＋SH-L1 ビュー依存色および簡易 NeRF 放射輝度場ボリュームレイマーチング `render_gaussian_splat_3d_item` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🌌 3D ガウシアンスプラッティング＆簡易 NeRF 合成 (#79)」タブ、MCP `compose_gaussian_splat_3d_or_nerf` ツール。

### 80. ~~Dolby Atmos 互換 ADM BWF ＆ 3D オブジェクト空間音響ミキサー~~ ✅ 実装済み（v15.0）
- **目的**: 7.1.4 チャンネルのベッド＋最大 16 個の移動 3D オーディオオブジェクトを空間配置・バイノーラル試聴し、映画・配信プラットフォーム納品対応の ITU-R BS.2076 ADM BWF（`.wav`）を完全オフライン生成できるようにする。
- **実装内容**:
  - `ve-core` / `ve-audio`: `SpatialAtmosConfig` / `AtmosBedLayout`（7.1.4 / 5.1.2 / 5.1 / BinauralMonitor）・移動軌道評価 `evaluate_atmos_object_position`（`Scene::spatial_atmos` / `EditCommand::SetSpatialAtmos`）、ITU-R BS.2076 準拠 `generate_adm_xml`・RIFF/WAVE `bext`/`axml`/`chna` チャンク付きマルチチャンネル書き出し `encode_adm_bwf_wav` ＆ 検証 `inspect_adm_bwf_wav`、VBAP 空間ベッド＋オブジェクト合成 `render_atmos_multichannel_adm_pcm` / `export_atmos_adm_bwf_file`、およびリアルタイム・バイノーラル HRTF（ITD/ILD）ヘッドホン試聴 `render_atmos_binaural_preview_stereo`。
  - `ve-app` / `ve-mcp`: Audio Hub 内「🎧 Dolby Atmos 互換 ADM BWF＆3D 空間音響ミキサー (#80)」タブ（トップダウン X-Y 3D レーダー付）、MCP `mix_spatial_atmos_and_export_adm_bwf` ツール（第 15 ドメイン `v150_hyperreal_spatial`・**全 124 MCP ツール / 15 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v150_gpu_surface_filmstrip_3dgs_and_atmos`。

---

## ✅ v16.0（実装済み）：Cinema VFX Studio Pro（#81〜#84）

### 81. ~~ローカル AI インペインティング（動画オブジェクト除去）＆ ロトマット 2.0~~ ✅ 実装済み（v16.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `v160_cinema_vfx` / `v160_render` モジュール — 複数楕円ソフトマスク領域 `InpaintRegion2D` と 3 種手法（`SpatioTemporalPatchMatch` / `EdgeGuidedDiffusion` / `BackgroundCleanPlate`）による周囲非マスク境界 8 方向パッチ補完、およびトリマップ＋色距離＋局所勾配ブーストによる髪の毛・半透明境界最適化＆スピル抑制 `RotoMatte2Config` / `apply_inpaint_and_roto_matte_2_pass`（`Scene::vfx_inpaint_roto2` / `EditCommand::SetInpaintRoto2`）を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🪄 ローカル AI インペインティング＆ロトマット 2.0 (#81)」タブ、MCP `apply_ai_inpaint_and_roto_matte_2` ツール。

### 82. ~~マルチレイヤー Deep Compositing（深度サンプル合成）~~ ✅ 実装済み（v16.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `DeepSample` / `DeepImage` / `DeepCompositingConfig`（`Scene::deep_compositing` / `EditCommand::SetDeepCompositing`）、OpenEXR Deep 準拠の Beer-Lambert 指数減衰整合体積分割 `split_overlapping_deep_sample`・`merge_deep_images`・`flatten_deep_pixel`、Pure-Rust コンパクトバイナリ `.vedeep` 入出力 `encode_deep_image_bytes` / `decode_deep_image_bytes`、および Deep ボリューメトリック霧合成＆深度サンプル数ヒートマップ `apply_deep_compositing_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🧊 マルチレイヤー Deep Compositing (#82)」タブ、MCP `compose_deep_depth_layers` ツール。

### 83. ~~6DoF SLAM カメラトラッキング ＆ AR オクルージョン合成~~ ✅ 実装済み（v16.0）
- **実装内容**:
  - `ve-core` / `ve-render`: ピンホールカメラ内部モデル `SlamCameraModel`・6DoF 軌跡＆疎 3D 点群＆地面平面フィッティング `solve_slam_6dof_trajectory`・`evaluate_slam_pose_at_time`・1-Undo 軌跡ベイク `build_slam_camera_bake_command`（`Scene::slam_ar` / `EditCommand::SetSlam6Dof`）、および実写前景による AR 深度オクルージョン＋地面グリッド＋疎点群オーバーレイ `apply_slam_ar_occlusion_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「📍 6DoF SLAM カメラトラッキング＆AR オクルージョン合成 (#83)」タブ、MCP `solve_6dof_slam_and_ar_occlusion` ツール。

### 84. ~~Camera RAW / CinemaDNG / ARRIRAW 互換デベイヤ ＆ ログパイプライン~~ ✅ 実装済み（v16.0）
- **実装内容**:
  - `ve-core` / `ve-render`: Bayer 4 配列（RGGB/BGGR/GRBG/GBRG）＆ 4 種カメラプロファイル（`CinemaDng16` / `ArriRawLogC4` / `RedRawIpp2` / `SonyVeniceXocn`）対応 `CameraRawDevelopConfig`（`Scene::camera_raw` / `EditCommand::SetCameraRawDevelop`）、5×5 勾配補正リニアデベイヤ `debayer_bayer_malvar_he_cutler`、Little-Endian TIFF/IFD（Tag 33421/33422 CFA）CinemaDNG 互換入出力 `encode_cinema_dng_raw` / `parse_cinema_dng_raw`、第 14 本目の組み込み WGSL Compute シェーダー `RAW_DEBAYER_V160_WGSL`（全 14 本 Naga 静的検証済）、および非破壊現像パス `develop_raw_bayer_frame_to_linear` / `apply_camera_raw_develop_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Color Hub 内「📷 Camera RAW / CinemaDNG / ARRIRAW デベイヤ＆ログ現像 (#84)」タブ、MCP `develop_camera_raw_and_debayer` ツール（第 16 ドメイン `v160_cinema_vfx_pro`・**全 128 MCP ツール / 16 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v160_inpaint_deep_slam_and_camera_raw`。

---

## ✅ v17.0（実装済み）：Pro Broadcast, Live Motion & Cloud-Free Mesh（#85〜#88）

### 85. ~~NDI / SMPTE ST 2110 互換 LAN 低遅延ビデオ＆オーディオバス~~ ✅ 実装済み（v17.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `BroadcastBusConfig` / `BroadcastPtpClock`（IEEE 1588-2008 PTP・90kHz RTP タイムスタンプ・`Scene::broadcast_bus` / `EditCommand::SetBroadcastBus`）、IEEE CRC-32 検証付きフレームパケット `encode_broadcast_frame_packet` / `decode_broadcast_frame_packet`・実 UDP ループバック検証 `verify_broadcast_udp_loopback`・RFC 4566 SMPTE ST 2110-20/30 SDP マニフェスト生成 `generate_st2110_sdp_manifest`、第 15 本目の組み込み WGSL Compute シェーダー `BROADCAST_YUV_PACK_V170_WGSL`（全 15 本 Naga 静的検証済）、CPU 決定論 UYVY422 パック往復 `pack_linear_frame_to_st2110_uyvy422` / `unpack_st2110_uyvy422_to_linear`、および放送セーフエリア／タリー／PTP HUD パス `apply_broadcast_bus_monitor_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「📡 NDI / SMPTE ST 2110 互換 LAN 低遅延ビデオ＆オーディオバス (#85)」タブ、MCP `configure_broadcast_lan_bus` ツール。

### 86. ~~ライブ字幕リアルタイム翻訳 ＆ 多言語同時焼込配信~~ ✅ 実装済み（v17.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `LiveMultilingualCaptionConfig` / `LiveSubtitleStreamTarget` / `GlossaryTerm`（`Scene::live_multilingual_captions` / `EditCommand::SetLiveMultilingualCaptions`）、オフライン用語集＋放送フレーズ辞書翻訳 `translate_live_caption_offline`・音声チャンク逐次取込 `ingest_live_audio_chunk_caption`・配信先別 WebVTT 出力 `export_live_stream_webvtt`、および単一／全言語同時焼込オーバーレイ `apply_live_multilingual_caption_burnin_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「🌐 ライブ字幕リアルタイム翻訳＆多言語同時焼込配信 (#86)」タブ、MCP `stream_live_multilingual_captions` ツール。

### 87. ~~P2P E2EE アセット同期 ＆ ライブカーソル音声通話（クラウドレス協働）~~ ✅ 実装済み（v17.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `P2pMeshCollabConfig` / `MeshPeerPresence` / `AssetChunkManifestEntry`（`Scene::p2p_mesh_collab` / `EditCommand::SetP2pMeshCollab`）、Pure-Rust ゼロ依存 Encrypt-then-MAC E2EE（RFC 8439 ChaCha20＋RFC 2104 HMAC-SHA256 認証タグ定数時間検証）`derive_mesh_session_key` / `encrypt_e2ee_chunk` / `decrypt_e2ee_chunk`、SHA-256 コンテンツアドレス差分チャンク同期 `split_asset_to_sync_chunks` / `diff_missing_asset_chunks`、ITU-T G.711 μ-law LAN 音声フレーム＆VAD `encode_lan_voice_frame_mulaw` / `decode_lan_voice_frame_mulaw` / `evaluate_voice_vad_db`、およびピアライブカーソル＆通話発話リング描画 `apply_p2p_mesh_peer_cursor_overlay_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: AI & Collab Hub 内「🔐 P2P E2EE アセット差分同期＆ライブカーソル音声通話 (#87)」タブ、MCP `sync_p2p_e2ee_mesh_and_voice` ツール。

### 88. ~~Euphonix / Tangent 互換ハードウェアカラーパネルマッピング~~ ✅ 実装済み（v17.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `ColorPanelMappingConfig` / `ColorPanelProtocol`（Tangent Hub / Euphonix EuCon / MIDI Trackball）/ `ColorPanelPage` / `ColorPanelSurfaceEvent`（`Scene::color_panel_mapping` / `EditCommand::SetColorPanelMapping`）、3-Way トラックボール＆リング＆ダイヤルの 1-Undo `SceneColorGrade` 変換 `apply_color_panel_event_to_grade` / `build_color_panel_grade_command`、Tangent Hub XML エクスポート `encode_tangent_hub_xml_map`、CRC-32 付き EuCon OLED/LED 返送パケット `encode_eucon_led_feedback_packet` / `decode_eucon_led_feedback_packet`、およびプレビュー 3-Way 偏向ゲージ HUD `apply_color_panel_surface_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Color Hub 内「🎛 Euphonix / Tangent 互換ハードウェアカラーパネルマッピング (#88)」タブ、MCP `map_hardware_color_panel_surface` ツール（第 17 ドメイン `v170_broadcast_mesh`・**全 132 MCP ツール / 17 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v170_broadcast_live_caption_mesh_and_color_panel`。

---

## ✅ v18.0（実装済み）：Next-Gen Autonomous Cinema & Post-Quantum Long-Term Archive（#89〜#92）

### 89. ~~自律マルチカム監督 AI ＆ 感情曲線ペーシング最適化~~ ✅ 実装済み（v18.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `AutonomousDirectorConfig` / `EmotionPacingArc`（4 演出アーク）/ `EmotionCurveSample` / `DirectorCameraCue`（`Scene::autonomous_director` / `EditCommand::SetAutonomousDirector`）、視聴者感情曲線＆自動スイッチング／ピーク B-Roll キューシート生成 `synthesize_emotion_curve_and_cues`・1-Undo タイムラインマーカー一括配置 `build_autonomous_director_markers_command`、および感情曲線スパークライン＆アクティブカメラ HUD `apply_autonomous_director_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: AI & Collab Hub 内「🎬 自律マルチカム監督 AI ＆ 感情曲線ペーシング最適化 (#89)」タブ、MCP `direct_autonomous_multicam_pacing` ツール。

### 90. ~~プロシージャル 3D 世界・気象・群衆ジェネレータ~~ ✅ 実装済み（v18.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `ProceduralWorldConfig` / `WorldBiomePreset`（アルプス・サイバーパンク都市・砂漠渓谷・海洋群島）/ `WeatherCondition`（晴天・豪雨・吹雪・雷雨）（`Scene::procedural_world` / `EditCommand::SetProceduralWorld`）、日英オフラインプロンプト解析 `parse_world_prompt_to_config`、マルチオクターブ fBm フラクタル地形 `sample_procedural_fbm_height`、Craig Reynolds Boids 3 ルール群衆シミュレーション `simulate_crowd_boids_at_time`、および透過背景プロシージャル合成パス `apply_procedural_world_background_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🌍 プロシージャル 3D 世界・気象・群衆ジェネレータ (#90)」タブ、MCP `generate_procedural_3d_world_weather_crowd` ツール。

### 91. ~~SMPTE DCP ＆ IMF 劇場・配信マスタリングパッケージャー~~ ✅ 実装済み（v18.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `CinemaMasteringPackageConfig` / `MasteringPackageFormat`（DCP 2K / DCP 4K / IMF App #2E）（`Scene::cinema_mastering` / `EditCommand::SetCinemaMastering`）、CIE 1931 XYZ D65 12-bit (2.6γ / DCI 48:52.37) 往復変換 `linear_srgb_to_xyz_d65_12bit` / `xyz_d65_12bit_to_linear_srgb`、SMPTE CPL/PKL/ASSETMAP XML 生成 `generate_smpte_cpl_xml` / `generate_smpte_pkl_xml` / `generate_smpte_assetmap_xml`、Dolby Atmos ADM 連携準拠監査 `audit_dcp_imf_compliance`、第 16 本目の組み込み WGSL Compute シェーダー `DCP_XYZ_D65_12BIT_V180_WGSL`（全 16 本 Naga 静的検証済）、および DCI Scope ガイド＆XYZ12 プレビュー `apply_dcp_imf_mastering_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「🎞 SMPTE DCP ＆ IMF 劇場・配信マスタリングパッケージャー (#91)」タブ、MCP `package_smpte_dcp_imf_master` ツール。

### 92. ~~耐量子署名 ＆ 自己修復パリティ付き長期保存アーカイブ~~ ✅ 実装済み（v18.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `PqArchiveConfig` / `PqSignatureScheme` / `ParityArchiveBundle`（`Scene::pq_archive` / `EditCommand::SetPqArchive`）、Pure-Rust ゼロ依存ポスト量子 Winternitz OTS+ (w=16, SHA-256 ハッシュチェーン＋チェックサム) 署名＆検証 `pq_wots_keygen_and_sign` / `pq_wots_verify`、Systematic Cauchy GF(2^8)（原始多項式 `0x11D`）Reed-Solomon 互換自己修復パリティ符号化＆任意シャード消失ガウス消去復元 `encode_gf256_rs_parity_archive` / `recover_gf256_rs_parity_archive`、50 年再現環境マニフェスト `build_50_year_repro_manifest_json`、および検証済みアーカイブシール HUD `apply_pq_archive_seal_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「🛡 耐量子署名（WOTS+）＆ 自己修復パリティ（GF(2^8) RS）50 年アーカイブ (#92)」タブ、MCP `seal_and_recover_pq_parity_archive` ツール（第 18 ドメイン `v180_cinema_archive`・**全 136 MCP ツール / 18 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v180_director_world_dcp_and_pq_archive`。

---

## ✅ v19.0（実装済み）：Neural Optical Flow, Virtual Production & Generative Cinema Foundry（#93〜#96）

### 93. ~~マルチスケール Optical Flow 2.0 ＆ 120fps/240fps フレーム補間・モーションブラー再合成~~ ✅ 実装済み（v19.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `OpticalFlowV2Config` / `OpticalFlowField2D` / `OpticalFlowRetimeReport`（`Scene::optical_flow_v2` / `EditCommand::SetOpticalFlowV2`）、マルチスケールピラミッド双方向 Horn-Schunck 密オプティカルフロー＆オクルージョン検出 `estimate_bidirectional_optical_flow`、任意時刻中間フレーム補間 `synthesize_interpolated_frame_rgba`、リタイム診断 `analyze_optical_flow_retime`、**第 17 本目の組み込み WGSL Compute シェーダー `OPTICAL_FLOW_WARP_V190_WGSL`**（全 17 本 Naga 静的検証済）、および方向性モーションブラー＆動きベクトル HUD `apply_optical_flow_v2_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🌊 Optical Flow 2.0 ＆ 120/240fps フレーム補間・モーションブラー再合成 (#93)」タブ、MCP `analyze_optical_flow_v2_and_retime` ツール。

### 94. ~~バーチャルプロダクション ICVFX（LED ウォール視差錐台・カメラトラッキング・モアレ低減）~~ ✅ 実装済み（v19.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `VirtualProdIcvfxConfig` / `LedWallGeometry`（円弧・フラット・270° ホースシュー・天井付 IBL）/ `IcvfxFrustumReport`（`Scene::virtual_prod_icvfx` / `EditCommand::SetVirtualProdIcvfx`）、6DoF カメラ視差錐台 UV 投影・ナイキストモアレ危険度・Genlock 位相診断 `compute_icvfx_frustum_projection`、およびインナー錐台モアレ低減ローパス＆アウター環境光ウォールパス `apply_icvfx_led_wall_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🎥 バーチャルプロダクション ICVFX（LED ウォール視差錐台・モアレ低減）(#94)」タブ、MCP `configure_virtual_production_icvfx` ツール。

### 95. ~~決定論プロシージャル Foley ＆ 映像イベント同期効果音ジェネレータ（48kHz）~~ ✅ 実装済み（v19.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `ProceduralFoleyConfig` / `FoleyEventKind`（足音・ウッシュ・シネマティックインパクト・雨環境音・クリック・ライザー）/ `FoleyEventCue`（`Scene::procedural_foley` / `EditCommand::SetProceduralFoley`）、決定論キュー配置 `plan_foley_cues_for_duration`、Pure-Rust 物理モデリング 48kHz ステレオ PCM＋Schroeder リバーブ合成 `synthesize_procedural_foley_stereo_pcm`、1-Undo タイムラインマーカー配置 `build_foley_markers_command`、および同期波形ストリップ HUD `apply_procedural_foley_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Audio Hub 内「🔊 決定論プロシージャル Foley ＆ 映像同期効果音ジェネレータ (#95)」タブ、MCP `synthesize_procedural_foley_score` ツール。

### 96. ~~ゼロ知識 C2PA 風来歴証明（マークル木コミットメント＆選択的開示検証）~~ ✅ 実装済み（v19.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `ZkProvenanceConfig` / `ProvenanceClaimKind` / `ProvenanceEditStep` / `ZkMerkleDisclosureProof`（`Scene::zk_provenance` / `EditCommand::SetZkProvenance`）、ソルト付き SHA-256 コミットメント `commit_provenance_step`、マークル木包含証明生成＆改ざん検知検証 `build_zk_provenance_merkle_proof` / `verify_zk_provenance_proof`、秘匿パラメータ非露出 C2PA 互換 JSON マニフェスト `export_c2pa_compatible_manifest_json`、および検証済みクレストバッジ HUD `apply_zk_provenance_badge_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「🔐 ゼロ知識 C2PA 風来歴証明（マークル木コミットメント＆選択的開示検証）(#96)」タブ、MCP `build_and_verify_zk_provenance` ツール（第 19 ドメイン `v190_neural_icvfx`・**全 140 MCP ツール / 19 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v190_optical_flow_icvfx_foley_and_zk_provenance`。

---

## ✅ v20.0（実装済み）：Neural Relighting, 4DGS Volumetric Editing & Spatial Audio 2.0（#97〜#100）

### 97. ~~固有画像分解（Albedo / Shading / Specular 分離）＆ 決定論 AI ポートレート再ライティング~~ ✅ 実装済み（v20.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `NeuralRelightConfig` / `RelightPreset`（Rembrandt / RimCyberpunk / GoldenHour / StudioSoftbox / FilmNoir）/ `VirtualRelightLamp` / `IntrinsicDecompositionSummary`（`Scene::neural_relight` / `EditCommand::SetNeuralRelight`）、Planckian 色温度変換 `kelvin_to_linear_rgb`、プリセット 3 点照明生成 `lamps_for_relight_preset`、エッジ保存 Retinex 固有画像分解（Albedo / Shading / Specular）`decompose_intrinsic_luma_buffers`、**第 18 本目の組み込み WGSL Compute シェーダー `INTRINSIC_RELIGHT_V200_WGSL`**（全 18 本 Naga 静的検証済）、および仮想 3 点再照明＆スペキュラ再合成パス `apply_neural_relight_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「💡 固有画像分解（Albedo/Shading/Specular）＆ ポートレート再ライティング (#97)」タブ、MCP `apply_intrinsic_neural_relighting` ツール。

### 98. ~~3D Gaussian Splatting インタラクティブ彫刻・色補正・時間変化 4DGS 再生エンジン~~ ✅ 実装済み（v20.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `Volumetric4DgsConfig` / `SplatSculptOpKind`（Carve / Inflate / Smooth / Tint / CropOutside）/ `FourDgsDeformMode`（Static / Breathing / OrbitTwist / WaveFlow）/ `SplatSculptStroke` / `Evaluated4DgsSplat`（`Scene::volumetric_4dgs` / `EditCommand::SetVolumetric4Dgs`）、任意時刻の球面調和（SH）色補正・ブラシ彫刻・時間キーフレーム 4DGS 評価 `evaluate_4dgs_splats_at_time`、および奥行きソート楕円ガウススプラット投影パス `apply_volumetric_4dgs_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🧊 3DGS インタラクティブ彫刻・SH 色補正 ＆ 時間変化 4DGS 再生エンジン (#98)」タブ、MCP `sculpt_and_render_4dgs_volume` ツール。

### 99. ~~物理音響レイトレーシング室内残響（3D 部屋ジオメトリ IR 生成 ＆ 動的ドップラー効果）~~ ✅ 実装済み（v20.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `AcousticRayRoomConfig` / `RoomMaterialPreset`（AnechoicBooth / WoodStudio / ConcertHall / ConcreteGarage / CathedralStone）/ `AcousticRayIrReport`（`Scene::acoustic_ray_room` / `EditCommand::SetAcousticRayRoom`）、相対速度ドップラー周波数比 `compute_doppler_pitch_ratio`、3D 鏡像法（Image-Source Method）によるステレオ/バイノーラル IR 合成＆Sabine RT60 算出 `synthesize_room_raytraced_stereo_ir`、移動音源ドップラー変調＋ステレオ畳み込み `convolve_mono_with_stereo_ir_doppler`、および音響マップ・RT60 HUD パス `apply_acoustic_ray_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Audio Hub 内「🏛 物理音響レイトレーシング室内残響（3D IR）＆ 動的ドップラー効果 (#99)」タブ、MCP `simulate_raytraced_room_acoustics_doppler` ツール。

### 100. ~~マルチシーン・マルチ解像度 一括 QA オートパイロット（PSE 光過敏/黒味/音割れ/リップシンク自動修正）~~ ✅ 実装済み（v20.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `QaAutopilotConfig` / `QaAutopilotReport` / `QaAutopilotFinding` / `QaIssueKind` / `QaIssueSeverity`（`Scene::qa_autopilot` / `EditCommand::SetQaAutopilot`）、ITU-R BT.1702 光過敏性（PSE）フラッシュ・黒味ギャップ・True Peak 超過・EBU R37 リップシンク・低コントラスト字幕・解像度チェックを一括診断する `run_multiscene_qa_autopilot`、1-Undo 自動修正コマンド群 `build_qa_autopilot_autofix_command`、および QA 監査バッジ HUD パス `apply_qa_autopilot_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「🛡 マルチシーン・マルチ解像度 一括 QA オートパイロット（PSE/黒味/音割れ/自動修正）(#100)」タブ、MCP `run_multiscene_qa_autopilot_and_fix` ツール（第 20 ドメイン `v200_neural_relight_4dgs`・**全 144 MCP ツール / 20 ドメイン**・**ロードマップ 100 機能達成**）、およびゴールデン視覚回帰テスト `golden_v200_relight_4dgs_acoustic_and_qa_autopilot`。

---

## ✅ v21.0（実装済み）：Collaborative Live Production Cloud-Free OS & Hardware Ecosystem 2.0（#101〜#104）

### 101. ~~分散型 LAN マルチマシン GPU レンダーファブリック（自動ノード検出・フレームタイル分割・耐障害再割当）~~ ✅ 実装済み（v21.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `LanRenderFabricConfig` / `LanFabricNode` / `LanFabricNodeStatus` / `LanRenderFabricPlan`（`Scene::lan_render_fabric` / `EditCommand::SetLanRenderFabric`）、ハートビート＆GPU スコア重み付き 4K/8K タイル分割＆離脱ノード自動再割当 `schedule_lan_render_tiles`、独立再計算 SHA-256 結合検証 `verify_tile_reassembly_sha256`、およびタイル境界＆フェイルオーバー HUD パス `apply_lan_fabric_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「🌐 分散型 LAN マルチマシン GPU レンダーファブリック (#101)」タブ、MCP `plan_lan_gpu_render_fabric` ツール。

### 102. ~~リアルタイム AR ライブスタジオ（クロマキー不要セグメンテーション＋3D 仮想セット合成）~~ ✅ 実装済み（v21.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `ArLiveStudioConfig` / `VirtualSetTheme`（NewsBroadcastDesk / CyberEsportsArena / MinimalistLoft / SciFiCommandBridge）/ `ArSegmentationReport`（`Scene::ar_live_studio` / `EditCommand::SetArLiveStudio`）、クロマキー不要前景マット推定 `estimate_keyless_foreground_matte`、**第 19 本目の組み込み WGSL Compute シェーダー `AR_LIVE_STUDIO_V210_WGSL`**（全 19 本 Naga 静的検証済）、およびスピル抑制＋仮想カメラ連動 3D セット＋仮想モニター合成パス `apply_ar_live_studio_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🎬 リアルタイム AR ライブスタジオ (#102)」タブ、MCP `configure_ar_live_studio_keyless` ツール。

### 103. ~~双方向 OSC / MIDI / DMX512 舞台照明 ＆ タイムコード（LTC / MTC）同期コントローラー~~ ✅ 実装済み（v21.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `StageLightingSyncConfig` / `DmxFixtureSpec` / `DmxFixtureKind` / `DmxArtNetFrame` / `LtcAudioReport`（`Scene::stage_lighting_sync` / `EditCommand::SetStageLightingSync`）、ビート・代表色連動 Art-Net 4 OpDmx（530B）・OSC・MIDI CC 生成 `generate_dmx_artnet_and_osc_frame`、SMPTE 12M 80-bit バイフェーズマーク 48kHz LTC 音声波形合成 `synthesize_smpte_ltc_pcm`、および DMX チャンネル＆LTC 波形 HUD パス `apply_stage_dmx_ltc_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Audio Hub 内「🎛 双方向 OSC / MIDI / DMX512 ＆ SMPTE LTC 同期 (#103)」タブ、MCP `generate_dmx512_osc_midi_ltc_sync` ツール。

### 104. ~~プロフェッショナル QC スコープ群（CIE 1931 色度図・3D LUT キューブ可視化・オーディオ位相相関・4x True Peak）~~ ✅ 実装済み（v21.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `ProQcScopeConfig` / `GamutStandard`（Rec.709 / DCI-P3 / Rec.2020）/ `ProQcScopeReport`（`Scene::pro_qc_scopes` / `EditCommand::SetProQcScopes`）、CIE 1931 xy 変換＆ガモット判定 `linear_srgb_to_cie1931_xy` / `is_cie_xy_in_gamut`、4x Catmull-Rom オーバーサンプリング True Peak (dBTP) ＆ L/R 位相相関測定 `measure_4x_true_peak_and_phase`、一括 QC 診断 `analyze_pro_qc_scopes`、および統合スコープ HUD パス `apply_pro_qc_scopes_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Color Hub 内「🔬 プロフェッショナル QC スコープ群 (#104)」タブ、MCP `analyze_pro_qc_scopes_cie_true_peak` ツール（第 21 ドメイン `v210_live_fabric_qc`・**全 148 MCP ツール / 21 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v210_lan_fabric_ar_live_dmx_and_pro_qc_scopes`。

---

## ✅ v22.0（実装済み）：Autonomous Story Engine, OpenUSD Native & Studio OS Complete（#105〜#108）

### 105. ~~Pure-Rust OpenUSD（`.usda`）ネイティブシーングラフ相互運用 ＆ カメラ/ライト/アニメーション往復~~ ✅ 実装済み（v22.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `OpenUsdStageConfig` / `UsdPrimSpec` / `UsdPrimKind`（Xform / Camera / Mesh / DomeLight）/ `UsdTimeSample` / `UsdRoundtripReport`（`Scene::openusd_stage` / `EditCommand::SetOpenUsdStage`）、外部 C++ SDK ゼロの `.usda` エクスポート＆再パース往復検証 `export_openusd_usda` / `parse_openusd_usda` / `verify_openusd_usda_roundtrip`、および 3D ワイヤーフレーム＆TimeSamples 投影パス `apply_openusd_stage_wireframe_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🌐 Pure-Rust OpenUSD（`.usda`）ネイティブシーングラフ (#105)」タブ、MCP `roundtrip_openusd_usda_stage` ツール。

### 106. ~~マルチエピソード番組バイブル ＆ キャラクター/アセット一貫性自動検証 AI プロデューサー~~ ✅ 実装済み（v22.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `SeriesBibleConfig` / `BibleCharacterRule` / `BibleViolationKind` / `SeriesBibleAuditReport`（`Scene::series_bible` / `EditCommand::SetSeriesBible`）、全シーン音量・解像度・字幕長/フォント・キャラ配色・アセット参照整合性を自動監査する `audit_project_against_series_bible`、1-Undo 自動修正コマンド生成 `build_series_bible_autofix_command`、およびキャラカラーパレット HUD パス `apply_series_bible_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: AI & Collab Hub 内「📘 マルチエピソード番組バイブル AI プロデューサー (#106)」タブ、MCP `audit_series_bible_consistency` ツール。

### 107. ~~決定論バイナリ差分パッチ配信（`.vepatch`）＆ 大規模チーム向けブランチ/マージ競合ビジュアル解決~~ ✅ 実装済み（v22.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `VepatchCollabConfig` / `ConflictResolutionStrategy` / `VepatchHeaderReport` / `ThreeWayMergeVisualReport`（`Scene::vepatch_collab` / `EditCommand::SetVepatchCollab`）、Magic `VEPATCH1`＋Base/Target SHA-256 厳格検証付き最小バイナリ差分パッチ生成・適用 `build_vepatch_binary` / `apply_vepatch_binary`、3-Way タイムライン競合解決 `resolve_three_way_timeline_conflicts`、およびブランチ差分 HUD パス `apply_vepatch_merge_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: AI & Collab Hub 内「🔀 決定論バイナリ差分パッチ（`.vepatch`）＆ 3-Way 競合解決 (#107)」タブ、MCP `build_apply_vepatch_and_merge_conflicts` ツール。

### 108. ~~Studio OS 統合診断コンソール・152 MCP ツール自己テスト ＆ 20 本内蔵 WGSL シェーダ完全統合スイート~~ ✅ 実装済み（v22.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `StudioOsDiagnosticConfig` / `StudioOsHealthReport`（`Scene::studio_os_diagnostic` / `EditCommand::SetStudioOsDiagnostic`）、統合ヘルス証明書算出 `evaluate_studio_os_health`、**第 20 本目の組み込み WGSL Compute シェーダー `STUDIO_OS_DIAGNOSTIC_V220_WGSL`**（全 20 本 Naga 静的検証済）、および SMPTE 参照バー付き統合ヘルスコンソール HUD パス `apply_studio_os_health_console_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「🏥 Studio OS 統合診断コンソール (#108)」タブ、MCP `run_studio_os_full_self_diagnostic` ツール（第 22 ドメイン `v220_usd_bible_os`・**全 152 MCP ツール / 22 ドメイン**・**全 108/108 ロードマップ項目 100% 完全達成**）、およびゴールデン視覚回帰テスト `golden_v220_openusd_bible_vepatch_and_studio_os_complete`。

---

## ✅ v23.0（実装済み）：Immersive Spatial MV-HEVC, ACES 2.0/OCIO v2, 4-Stem Music Mixer & Film Print Lab（#109〜#112）

### 109. ~~Apple Vision Pro / Spatial Video（MV-HEVC / Stereo 視差＆コンフォートゾーン自動最適化）~~ ✅ 実装済み（v23.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `SpatialStereoMvHevcConfig` / `StereoProjectionLayout`（SideBySide / OverUnder / AnaglyphRedCyan / MvHevcSpatial）/ `SpatialComfortZoneReport`（`Scene::spatial_video_stereo` / `EditCommand::SetSpatialVideoStereo`）、Vergence-Accommodation 許容角（≤ 1.5°）自動解析＆安全 IPD/視差クランプ `analyze_spatial_video_comfort_zone`、MV-HEVC (`vexu`/`hfov`/`stri`) メタデータ JSON 生成 `build_mv_hevc_spatial_metadata_json`、**第 21 本目の組み込み WGSL Compute シェーダー `SPATIAL_STEREO_V230_WGSL`**（全 21 本 Naga 静的検証済）、およびステレオ合成＆視差 HUD パス `apply_spatial_video_stereo_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🥽 Spatial Video / MV-HEVC ステレオ視差＆コンフォート最適化 (#109)」タブ、MCP `configure_spatial_video_mv_hevc` ツール。

### 110. ~~OpenColorIO v2（`.ocio`）＆ ACES 2.0 Output Transform（JMh 知覚色域圧縮 / DRT）ネイティブエンジン~~ ✅ 実装済み（v23.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `Aces20ColorConfig` / `Aces20OutputDevice`（SDR Rec.709 100nit / HDR PQ 1000・4000nit / DCI-P3 48nit / Rec.2020 HLG 1000nit）/ `OcioV2ProfileReport`（`Scene::aces20_ocio` / `EditCommand::SetAces20Ocio`）、Pure-Rust `.ocio` v2.3 コンフィグ往復生成＆検証 `export_ocio_v2_config` / `parse_ocio_v2_config` / `verify_ocio_v2_roundtrip`、JMh 知覚色域圧縮＋ハイライトロールオフ DRT `evaluate_aces20_drt_pixel`、および `apply_aces20_ocio_drt_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Color Hub 内「🎨 OpenColorIO v2 (.ocio) ＆ ACES 2.0 Output Transform (#110)」タブ、MCP `configure_aces20_ocio_v2_transform` ツール。

### 111. ~~オフライン 4-Stem 音楽分離ミキサー（Vocals / Drums / Bass / Other）＆ ビート同期リミックスエンジン~~ ✅ 実装済み（v23.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `MusicStemMixerConfig` / `StemRemixPreset`（OriginalMix / KaraokeVocalCut / DrumAndBassBoost / AmbientInstrumental / DialogueDuckBed）/ `StemSeparationReport`（`Scene::music_stem_mixer` / `EditCommand::SetMusicStemMixer`）、Pure-Rust 帯域＋Mid/Side＋HPSS トランジェント分離＆ピーク保護リミッター付き再合成 `separate_and_remix_4_stems`、および 4-Stem レベルメーター HUD `apply_music_stem_mixer_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Audio Hub 内「🎚 オフライン 4-Stem 音楽分離ミキサー (#111)」タブ、MCP `remix_4_stem_music_offline` ツール。

### 112. ~~プロ映画ラボ：アナログ 16mm/35mm/65mm フィルムグレイン・ハレーション・ゲートウィーブ物理シミュレータ~~ ✅ 実装済み（v23.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `FilmPrintLabConfig` / `FilmStockEmulation`（Kodak 5219 500T / Kodak 5207 250D / Fuji Eterna 500 / Ilford HP5+ 16mm B&W / IMAX 65mm 250D）/ `FilmLabMetricsReport`（`Scene::film_print_lab` / `EditCommand::SetFilmPrintLab`）、ゲートウィーブ変位算出 `compute_film_gate_weave_offset`、フレーム物理メトリクス `compute_film_lab_frame_metrics`、および 3 層乳剤グレイン・赤層ハレーション・光学ビネットパス `apply_film_print_lab_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Color Hub 内「🎞 プロ映画ラボ (#112)」タブ、MCP `configure_film_print_lab_physics` ツール（第 23 ドメイン `v230_spatial_aces_stem_film`・**全 156 MCP ツール / 23 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v230_spatial_aces20_stem_mixer_and_film_print_lab`。

---

## ✅ v24.0（実装済み）：Pro Interchange 2.0, Motion Design Physics & Live Multi-View Wall（#113〜#116）

### 113. ~~Pure-Rust Alembic / FBX ASCII カメラ・メッシュアニメーション往復パーサ＆エクスポータ~~ ✅ 実装済み（v24.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `AlembicFbxConfig` / `Interchange3DFormat`（FBX 7.4 ASCII / Alembic ASCII）/ `InterchangeCameraKey` / `InterchangeMeshNode` / `Interchange3DRoundtripReport`（`Scene::alembic_fbx_interchange` / `EditCommand::SetAlembicFbxInterchange`）、往復検証 `export_interchange_3d_ascii` / `parse_interchange_3d_ascii` / `verify_interchange_3d_roundtrip`、および 3D ワイヤーフレーム＆カメラ軌道投影 `apply_alembic_fbx_wireframe_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「📦 Pure-Rust Alembic / FBX ASCII 3D 相互運用 (#113)」タブ、MCP `roundtrip_alembic_fbx_ascii_scene` ツール。

### 114. ~~リアルタイムマルチビュー監視ウォール（4/9/16 分割＋赤/緑タリー＋音声 VU＋UMD ラベル＆第 22 WGSL）~~ ✅ 実装済み（v24.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `MultiviewWallConfig` / `MultiviewGridLayout`（2×2 / 3×3 / 4×4）/ `MultiviewTileTally` / `MultiviewWallReport`（`Scene::multiview_wall` / `EditCommand::SetMultiviewWall`）、グリッド解析 `evaluate_multiview_wall_layout`、**第 22 本目の組み込み WGSL Compute シェーダー `MULTIVIEW_WALL_V240_WGSL`**（全 22 本 Naga 静的検証済）、およびマルチビュー描画パス `apply_multiview_wall_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「📺 リアルタイムマルチビュー監視ウォール (#114)」タブ、MCP `configure_multiview_monitoring_wall` ツール。

### 115. ~~プロシージャル 2D/3D タイポグラフィ物理（文字単位重力・ばね・流体溶解・モーフィング）~~ ✅ 実装済み（v24.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `TypographyPhysicsConfig` / `TypographyPhysicsMode`（GravityBounce / SpringChainWave / FluidDissolve / HelixMorph3D）/ `GlyphPhysicsState`（`Scene::typography_physics` / `EditCommand::SetTypographyPhysics`）、文字単位決定論物理シミュレーション `simulate_typography_physics_glyphs` および描画パス `apply_typography_physics_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🔤 プロシージャル 2D/3D タイポグラフィ物理 (#115)」タブ、MCP `simulate_typography_physics_motion` ツール。

### 116. ~~放送規格サブタイトル EBU-TT-D / TTML / IMSC1.1 完全準拠入出力＆ルビ/縦書き変換~~ ✅ 実装済み（v24.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `BroadcastSubtitleConfig` / `BroadcastSubtitleStandard`（EBU-TT-D / IMSC 1.1 Text / TTML2）/ `BroadcastSubtitleCue`（`Scene::broadcast_subtitles` / `EditCommand::SetBroadcastSubtitles`）、ルビ `tts:ruby`・縦書き `tbrl` 対応 XML 往復検証 `export_broadcast_ttml_xml` / `parse_broadcast_ttml_xml` / `verify_broadcast_subtitle_roundtrip`、およびセーフエリア HUD `apply_broadcast_subtitle_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「💬 放送規格サブタイトル EBU-TT-D / TTML / IMSC 1.1 (#116)」タブ、MCP `roundtrip_broadcast_ebuttd_imsc_subtitles` ツール（第 24 ドメイン `v240_interchange_multiview_typo_ttml`・**全 160 MCP ツール / 24 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v240_alembic_multiview_typo_physics_and_broadcast_ttml`。

---

## ✅ v25.0（実装済み）：Autonomous Finishing, Shot Matching AI & Hardware Control Surface 3.0（#117〜#120）

### 117. ~~マルチカメラ自動カラーマッチ AI（ColorChecker 24 パッチ 3×3 CCM＋`.cube` 3D LUT＆第 23 WGSL）~~ ✅ 実装済み（v25.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `ColorCheckerMatchConfig` / `ColorChartStandard`（X-Rite Classic 24 / SG 24-Core / SpyderCheckr 24）/ `ColorCheckerMatchReport`（`Scene::colorchecker_match` / `EditCommand::SetColorCheckerMatch`）、24 パッチ観測 RGB からのリッジ回帰最小二乗 3×3 CCM 解決 `solve_colorchecker_3x3_ccm`、Adobe `.cube` 3D LUT 決定論出力 `export_ccm_cube_lut_3d`、**第 23 本目の組み込み WGSL Compute シェーダー `COLORCHECKER_CCM_V250_WGSL`**（全 23 本 Naga 静的検証済）、および CCM 適用＆24 パッチ HUD パス `apply_colorchecker_ccm_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Color Hub 内「🎨 マルチカメラ ColorChecker 24 CCM 自動マッチ (#117)」タブ、MCP `match_multicam_colorchecker_ccm` ツール。

### 118. ~~スマートローリングシャッター＆レンズブリージング自動補正（フレーム間ワープ場推定）~~ ✅ 実装済み（v25.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `RollingShutterBreathingConfig` / `SensorReadoutDirection`（TopToBottom / BottomToTop / LeftToRight）/ `RollingShutterCorrectionReport`（`Scene::rolling_shutter_fix` / `EditCommand::SetRollingShutterFix`）、スキュー角＆オートクロップズーム算出 `analyze_rolling_shutter_and_breathing`、およびサブピクセル双線形逆ワープ補正パス `apply_rolling_shutter_breathing_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「📷 スマートローリングシャッター＆レンズブリージング補正 (#118)」タブ、MCP `correct_rolling_shutter_and_breathing` ツール。

### 119. ~~オープン・コントロールサーフェス 3.0（MIDI 2.0 UMP / Mackie HUI / EuCon モーターフェーダー）~~ ✅ 実装済み（v25.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `ControlSurfaceV3Config` / `ControlSurfaceProtocol`（MIDI 2.0 UMP 32-bit / Mackie HUI 14-bit / EuCon）/ `MotorFaderChannel` / `ControlSurfaceSyncReport`（`Scene::control_surface_v3` / `EditCommand::SetControlSurfaceV3`）、64-bit UMP パケット生成 `encode_midi2_ump_fader_packet`、14-bit HUI パケット生成 `encode_mackie_hui_fader_packet`、8ch 同期ハッシュ評価 `evaluate_control_surface_automation`、およびフェーダーバンク HUD パス `apply_control_surface_v3_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Audio Hub 内「🎚 コントロールサーフェス 3.0 (#119)」タブ、MCP `sync_control_surface_midi2_hui` ツール。

### 120. ~~マルチリージョン自動ローカライズ・パッケージャ（音声吹替尺合わせ＋字幕＋タイトル一括ビルド）~~ ✅ 実装済み（v25.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `MultiRegionLocalizeConfig` / `RegionLocaleTarget` / `RegionPackageEntry` / `MultiRegionPackageReport`（`Scene::multi_region_localize` / `EditCommand::SetMultiRegionLocalize`）、吹替テンポ比率・自然伸縮レンジ検証＆一括納品マニフェスト生成 `plan_multi_region_localization_packages`、および納品バッジ HUD パス `apply_multi_region_localize_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「🌍 マルチリージョン自動ローカライズ・パッケージャ (#120)」タブ、MCP `package_multi_region_localizations` ツール（第 25 ドメイン `v250_finishing_shutter_surface_localize`・**全 164 MCP ツール / 25 ドメイン**）、およびゴールデン視覚回帰テスト `golden_v250_colorchecker_rolling_surface_and_multiregion`。

---

## ✅ v26.0（実装済み — 全 124/124 完全達成）：Studio OS Ultra — Zero-Downtime Live Play-Out, Archival Vault 2.0 & Complete Benchmark Suite（#121〜#124）

### 121. ~~24/7 無停止オートメーション・プレイアウト（SCTE-35 広告挿入＆フェイルセーフ緊急差し替え＆第 24 WGSL）~~ ✅ 実装済み（v26.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `LivePlayoutConfig` / `PlayoutFailoverMode`（EmergencySlate / HoldLastGoodFrame / BackupPlaylistLoop）/ `Scte35SpliceEvent` / `PlayoutScheduleReport`（`Scene::live_playout` / `EditCommand::SetLivePlayout`）、ANSI/SCTE-35 `splice_insert` バイナリセクション＋MPEG-2 CRC-32 生成 `encode_scte35_splice_insert_packet` / `crc32_mpeg2` / `evaluate_playout_automation_schedule`、**第 24 本目の組み込み WGSL Compute シェーダー `PLAYOUT_SCTE35_V260_WGSL`**（全 24 本 Naga 静的検証済）、および緊急スレート＆ON-AIR HUD パス `apply_playout_scte35_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「📡 24/7 無停止オートメーション・プレイアウト (#121)」タブ、MCP `configure_live_playout_scte35` ツール。

### 122. ~~LTO / LTFS テープ＆コールドストレージ向け TAR/Index マニフェスト＆自己修復パリティ管理~~ ✅ 実装済み（v26.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `LtoLtfsVaultConfig` / `LtoGeneration`（LTO-8 / LTO-9 / LTO-10）/ `LtfsTapeFileEntry` / `LtfsVaultArchiveReport`（`Scene::lto_ltfs_vault` / `EditCommand::SetLtoLtfsVault`）、512B POSIX USTAR TAR ヘッダ生成 `build_ustar_header_block`・LTFS Index v2.5 XML 生成 `export_ltfs_index_xml`・往復検証 `verify_ltfs_vault_archive_roundtrip`、および検証 HUD パス `apply_ltfs_vault_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「📼 LTO / LTFS コールドアーカイブ Vault 2.0 (#122)」タブ、MCP `archive_lto_ltfs_vault_manifest` ツール。

### 123. ~~GPU/CPU 全 24 WGSL パイプライン統合マイクロベンチマーク＆回帰トレースプロファイラ~~ ✅ 実装済み（v26.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `WgslBenchmarkSuiteConfig` / `BenchmarkResolutionTier`（1080p / 4K / 8K）/ `WgslShaderMicroBenchEntry` / `WgslBenchmarkSuiteReport`（`Scene::wgsl_bench_suite` / `EditCommand::SetWgslBenchSuite`）、全 24 WGSL 帯域＆フレーム予算評価 `evaluate_wgsl_pipeline_micro_benchmark` およびプロファイラ HUD パス `apply_wgsl_bench_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「⏱ 全 24 WGSL パイプライン統合マイクロベンチマーク (#123)」タブ、MCP `run_wgsl_24_pipeline_microbench` ツール。

### 124. ~~Studio OS v26.0 Ultra 完全認定スイート（168 MCP ツール / 26 ドメイン・全 24 WGSL・全 124/124 項目自己認証）~~ ✅ 実装済み（v26.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `StudioOsV26CertifiedConfig` / `CertificationChecklistItem` / `StudioOsV26CertificationReport`（`Scene::studio_os_v26_certified` / `EditCommand::SetStudioOsV26Certified`）、最終自己認定証明書発行 `evaluate_studio_os_v26_certification`、およびゴールド認定シール HUD パス `apply_studio_os_v26_certified_hud_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「🏆 Studio OS v26.0 Ultra 完全認定スイート (#124)」タブ、MCP `certify_studio_os_v26_complete` ツール（第 26 ドメイン `v260_playout_lto_bench_certified`・**全 168 MCP ツール / 26 ドメイン**・**124/124 完全達成**）、およびゴールデン視覚回帰テスト `golden_v260_playout_scte35_ltfs_wgsl24_and_studio_os_ultra_certified`。

---

## ✅ v27.0（実装済み）：Finishing VFX, Pro Mastering, Auto Lip-Sync & Interactive Chapters（#125〜#128）

### 125. ~~Brown-Conrady レンズ歪み補正＆アナモルフィック・ブリージング光学キャリブレーション（第 25 WGSL）~~ ✅ 実装済み（v27.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `LensDistortionConfig` / `AnamorphicDesqueeze`（1.0x〜2.0x）/ `LensCalibrationPreset`（`Scene::lens_distortion` / `EditCommand::SetLensDistortion`）、Brown-Conrady 放射/接線歪み＋Newton-Raphson 逆歪み（Redistort）＋9×9 サブピクセル往復検証 `evaluate_lens_calibration_roundtrip`、**第 25 本目の組み込み WGSL Compute シェーダー `LENS_DISTORTION_V270_WGSL`**、および R/B 色収差＆キャリブレーション格子パス `apply_lens_distortion_v270_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🔭 レンズ歪み補正＆アナモルフィック光学 (#125)」タブ、MCP `configure_lens_distortion_anamorphic` ツール。

### 126. ~~プロ・マスタリング 3 バンドコンプ＆4x True-Peak ブリックウォールリミッタ (ITU-R BS.1770-4)~~ ✅ 実装済み（v27.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `MasteringDynamicsConfig` / `MasteringTargetStandard`（EBU R128 / YouTube / Cinema / Podcast / Club）/ `MultibandBandSpec`（`Scene::mastering_dynamics` / `EditCommand::SetMasteringDynamics`）、Linkwitz-Riley 3 バンド分割＋4x Catmull-Rom 補間 True-Peak 検出＆ブリックウォールリミッタ `process_multiband_and_true_peak_limiter`、および GR＆dBTP メーター HUD パス `apply_mastering_dynamics_hud_pass` を統合。
  - `ve-app` / `ve-mcp`: Audio Hub 内「🎚 プロ・マスタリング 3 バンドコンプ＆True-Peak リミッタ (#126)」タブ、MCP `analyze_multiband_mastering_limiter` ツール。

### 127. ~~JA/EN 自動リップシンク音素タイムライン＆Viseme キーフレーム焼き込み~~ ✅ 実装済み（v27.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `AutoLipSyncConfig` / `VisemeKind`（7 クラス SIL/AA/IY/UW/EH/OW/MBP）/ `LipSyncLanguage`（`Scene::auto_lipsync` / `EditCommand::SetAutoLipSync`）、日本語かな/漢字/英語テキストからの決定論音素アライメント＆共調音平滑化 `extract_viseme_timeline_from_scene`、および口形ライブ HUD パス `apply_auto_lipsync_viseme_hud_pass` を統合。
  - `ve-app` / `ve-mcp`: AI & Collab Hub 内「👄 自動リップシンク音素タイムライン＆Viseme (#127)」タブ、MCP `generate_auto_lipsync_viseme_timeline` ツール。

### 128. ~~インタラクティブ動画チャプター一括オーサリング (YouTube / WebVTT / FFMETADATA1 / Podcast JSON v1.2)~~ ✅ 実装済み（v27.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `InteractiveChapterConfig` / `ChapterExportFormat`（`Scene::interactive_chapters` / `EditCommand::SetInteractiveChapters`）、タイムラインマーカーからの 4 フォーマット一括出力＆WebVTT パーサー往復検証 `author_interactive_chapters` / `parse_webvtt_chapters`、および進行バー HUD パス `apply_interactive_chapter_hud_pass` を統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「📑 インタラクティブ動画チャプター一括オーサリング (#128)」タブ、MCP `author_interactive_video_chapters` ツール（第 27 ドメイン `v270_lens_mastering_lipsync_chapters`・**全 172 MCP ツール / 27 ドメイン**・**全 25 本 WGSL**）、およびゴールデン視覚回帰テスト `golden_v270_lens_mastering_lipsync_and_interactive_chapters`。

---

## ✅ v28.0（実装済み）：Cinema Denoise, 3D Projection, Speech Enhancer & Supplemental IMF（#129〜#132）

### 129. ~~時間軸デノイズ＆フィルムデグレインフィルタ（Temporal NLM / Wavelet Denoiser & 第 26 WGSL）~~ ✅ 実装済み（v28.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `TemporalDenoiseConfig` / `DenoiseProfile`（ISO 800 / ISO 6400 / 35mm Degrain / Animation / Custom）/ `DenoiseQualityReport`（`Scene::temporal_denoise` / `EditCommand::SetTemporalDenoise`）、2D ラプラシアン MAD ノイズ推定 `estimate_noise_sigma_mad`・品質ベンチ `evaluate_temporal_denoise_report`、**第 26 本目の組み込み WGSL Compute シェーダー `TEMPORAL_DENOISE_V280_WGSL`**、およびエッジ保存 YCbCr バイラテラルデノイズパス `apply_temporal_denoise_v280_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🧼 時間軸 NLM/ウェーブレットデノイズ＆フィルムデグレイン (#129)」タブ、MCP `configure_temporal_nlm_denoise` ツール。

### 130. ~~3D カメラプロジェクション＆マットペインティング・パララックス合成~~ ✅ 実装済み（v28.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `CameraProjectionConfig` / `ProjectionSurfaceKind`（MultiPlane / FlatBackdrop / CurvedCyclorama / BoxRoomCorner）/ `CameraProjectionReport`（`Scene::camera_projection` / `EditCommand::SetCameraProjection`）、多層深度視差 UV 投影 `project_camera_parallax_uv`・35mm 換算焦点距離＆推奨オーバースキャン診断 `evaluate_camera_projection_parallax`、および多層パララックス＆視野錐台 HUD パス `apply_camera_projection_v280_pass` を統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🎥 3D カメラプロジェクション＆マットペインティング・パララックス (#130)」タブ、MCP `configure_3d_camera_projection_matte` ツール。

### 131. ~~対話・ナレーション自動ノイズ除去＆デエッサー／デリバーブ（Spectral Speech Enhancer）~~ ✅ 実装済み（v28.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `SpeechEnhancerConfig` / `SpeechEnhancePreset`（Podcast / Interview / Broadcast / Aggressive / Custom）/ `SpeechEnhanceReport`（`Scene::speech_enhancer` / `EditCommand::SetSpeechEnhancer`）、ハイパス＋環境ノイズ減衰＋5〜9kHz サイドチェイン De-Esser＋残響テール抑圧 De-Reverb `process_spectral_speech_enhancer`、および SNR/GR メーター HUD パス `apply_speech_enhancer_hud_pass` を統合。
  - `ve-app` / `ve-mcp`: Audio Hub 内「🎙 対話・ナレーション自動ノイズ除去＆デエッサー／デリバーブ (#131)」タブ、MCP `enhance_dialogue_speech_deess_dereverb` ツール。

### 132. ~~マルチフォーマット納品プリセット＆IMF/CPL 差分パッケージング（Supplemental IMP）~~ ✅ 実装済み（v28.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `SupplementalImfConfig` / `ImfApplicationProfile`（App#2E 4K HDR / App#2 HD SDR / App#4 Archival / App#5 ACES）/ `SupplementalImfReport`（`Scene::supplemental_imf` / `EditCommand::SetSupplementalImf`）、SMPTE ST 2067-2 準拠 Supplemental CPL / ASSETMAP / PKL XML + SHA-256 ダイジェスト一括生成＆往復検証 `build_supplemental_imp_manifest` / `verify_supplemental_imp_roundtrip`、および帯域削減バッジ HUD パス `apply_supplemental_imf_hud_pass` を統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「📦 IMF/CPL 差分パッケージング（Supplemental IMP）(#132)」タブ、MCP `package_supplemental_imp_manifest` ツール（第 28 ドメイン `v280_denoise_projection_speech_imf`・**全 176 MCP ツール / 28 ドメイン**・**全 26 本 WGSL**）、およびゴールデン視覚回帰テスト `golden_v280_denoise_projection_speech_and_supplemental_imf`。

## ✅ v29.0（実装済み）：Pro Chroma Keyer, Continuity AI, DAW Interchange & WebRTC Review（#133〜#136）

### 133. ~~リアルタイム・グリーンスクリーン・スピル抑制＆エッジデコンタミネーション（第 27 WGSL Pro Keyer）~~ ✅ 実装済み（v29.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `ProChromaKeyerConfig` / `ChromaScreenColor`（Green / Blue / Custom）/ `ProKeyerViewMode`（FinalComposite / AlphaMatte / SpillMap / StatusOverlay）/ `ProChromaKeyerReport`（`Scene::pro_chroma_keyer` / `EditCommand::SetProChromaKeyer`）、色差マット＆補色スピル抑制＆エッジ色境界デコンタミネーション `evaluate_pro_keyer_pixel` / `evaluate_pro_chroma_keyer_quality`、**第 27 本目の組み込み WGSL Compute シェーダー `PRO_CHROMA_KEYER_V290_WGSL`**、および決定論クロマキー＆品質 HUD パス `apply_pro_chroma_keyer_v290_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: VFX & Motion Hub 内「🟩 プロ・クロマキーヤー＆スピル抑制／エッジデコンタミ (#133)」タブ、MCP `configure_pro_chroma_keyer_despill` ツール。

### 134. ~~AI ショット連続性チェッカー＆180 度ルール・視線・衣装コンティニュイティ監査~~ ✅ 実装済み（v29.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `ShotContinuityConfig` / `ContinuityShotEntry` / `EyelineDirection` / `ContinuityViolationKind` / `ShotContinuityReport`（`Scene::shot_continuity` / `EditCommand::SetShotContinuity`）、隣接ショット間の 180 度ルール違反・視線方向（アイライン）不一致・衣装タグ変化・照明色温度ジャンプを一括監査する `audit_shot_continuity`、および連続性スコア HUD パス `apply_shot_continuity_hud_pass` を統合。
  - `ve-app` / `ve-mcp`: AI & Collab Hub 内「🎬 AI ショット連続性チェッカー＆180度ルール／視線・衣装監査 (#134)」タブ、MCP `audit_shot_continuity_180_rule` ツール。

### 135. ~~タイムコード同期マルチトラック MIDI / DAW 連携（Reaper `.rpp` / AAF 拡張交換）~~ ✅ 実装済み（v29.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `DawInterchangeConfig` / `DawExchangeFormat`（Both / ReaperRpp / AafXmlExt）/ `DawInterchangeReport`（`Scene::daw_interchange` / `EditCommand::SetDawInterchange`）、タイムラインのトラック・クリップ・マーカー・BPM テンポマップから REAPER `.rpp` ＆ 拡張 AAF-XML を生成しパーサー往復検証する `export_daw_interchange_bundle` / `parse_reaper_rpp_tracks`、および DAW 同期ステータス HUD パス `apply_daw_interchange_hud_pass` を統合。
  - `ve-app` / `ve-mcp`: Audio Hub 内「🎹 タイムコード同期 DAW / MIDI 交換（Reaper .rpp ＆ 拡張 AAF-XML）(#135)」タブ、MCP `export_daw_reaper_rpp_aaf` ツール。

### 136. ~~低遅延 WebRTC / WHIP ライブプレビュー＆リモートクライアント試写ルーム~~ ✅ 実装済み（v29.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `WebRtcReviewConfig` / `WebRtcVideoCodec`（H.264 / AV1 / VP9）/ `WebRtcReviewReport`（`Scene::webrtc_review` / `EditCommand::SetWebRtcReview`）、RFC 8829 / WHIP 準拠 SDP Offer・DTLS SHA-256 フィンガープリント・ガラス間遅延バジェット検証 `build_whip_sdp_offer` / `verify_whip_sdp_offer`、および LIVE レイテンシ HUD パス `apply_webrtc_review_hud_pass` を統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「📡 低遅延 WebRTC / WHIP ライブプレビュー＆リモート試写ルーム (#136)」タブ、MCP `create_webrtc_whip_review_room` ツール（第 29 ドメイン `v290_keyer_continuity_daw_webrtc`・**全 180 MCP ツール / 29 ドメイン**・**全 27 本 WGSL**）、およびゴールデン視覚回帰テスト `golden_v290_keyer_continuity_daw_and_webrtc`。

## ✅ v30.0（実装済み）：Studio OS v30.0 Apex Edition（#137〜#140 — 全 140/140 完全達成！）

### 137. ~~ハードウェア HDR キャリブレーション＆3D LUT 検証レポート（第 28 WGSL Delta-E 2000 Verifier）~~ ✅ 実装済み（v30.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `HdrCalibrationConfig` / `HdrMasteringTarget`（Rec.2020 PQ 1000 / PQ 4000 / HLG 1000 / DCI-P3 D65）/ `HdrCalibrationReport`（`Scene::hdr_calibration` / `EditCommand::SetHdrCalibration`）、ISO/CIE 11664-6 厳密 CIEDE2000 色差計算 `ciede2000_delta_e`・12 パッチ検証＆LUT SHA-256 署名 `evaluate_hdr_lut_calibration_v300`、**第 28 本目の組み込み WGSL Compute シェーダー `HDR_DELTAE2000_V300_WGSL`**、および決定論 HDR キャリブレーション＆ΔE2000 合格バッジ HUD パス `apply_hdr_calibration_v300_pass` を `RenderGraph` へ統合。
  - `ve-app` / `ve-mcp`: Color Hub 内「🎯 ハードウェア HDR キャリブレーション＆3D LUT ΔE2000 検証 (#137)」タブ、MCP `calibrate_hdr_3d_lut_delta_e2000` ツール。

### 138. ~~クラッシュレス分散キャッシュ＆プロジェクトスナップショット Git-like ブランチタイムライン~~ ✅ 実装済み（v30.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `BranchTimelineConfig` / `TimelineSnapshotNode` / `BranchMergeStrategy` / `BranchTimelineReport`（`Scene::branch_timeline` / `EditCommand::SetBranchTimeline`）、コンテンツアドレス SHA-256 スナップショット作成 `create_timeline_snapshot`・DAG 親リンク整合性＆WAL 分散キャッシュ検証 `verify_branch_timeline_dag`、およびブランチ＆キャッシュヒット率 HUD パス `apply_branch_timeline_hud_pass` を統合。
  - `ve-app` / `ve-mcp`: Edit Hub 内「🌿 Git-like ブランチタイムライン＆クラッシュレス分散キャッシュ (#138)」タブ、MCP `manage_git_branch_timeline_snapshot` ツール。

### 139. ~~全 28 WGSL ＆ 184 MCP ツール・パフォーマンス回帰自動ゲート（Zero-Regression Harness）~~ ✅ 実装済み（v30.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `ZeroRegressionConfig` / `RegressionGateProfile`（StrictReleaseCi / Realtime4k60Budget / Archive8k30Budget）/ `ZeroRegressionReport`（`Scene::zero_regression` / `EditCommand::SetZeroRegression`）、全 28 本 WGSL・全 184 MCP / 30 ドメイン・フレーム/メモリ予算を一括自動判定する `evaluate_zero_regression_harness`、および自動ゲート PASS HUD パス `apply_zero_regression_hud_pass` を統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「🛡 全 28 WGSL ＆ 184 MCP パフォーマンス回帰自動ゲート (#139)」タブ、MCP `run_zero_regression_harness_v30` ツール。

### 140. ~~Studio OS v30.0 Apex 完全認定スイート（140/140 項目・全 28 WGSL・全 184 MCP ツール）~~ ✅ 実装済み（v30.0）
- **実装内容**:
  - `ve-core` / `ve-render`: `ApexCertificationConfig` / `ApexCertificationTier`（StudioOsApex140 / BroadcastMasterApex / CinemaFinishingApex）/ `ApexCertificationReport`（`Scene::apex_certification` / `EditCommand::SetApexCertification`）、140/140 ロードマップ完全達成を FIPS SHA-256 署名付きで認定する `evaluate_studio_os_v30_apex_certification`、およびゴールド認定バッジ HUD パス `apply_apex_certification_hud_pass` を統合。
  - `ve-app` / `ve-mcp`: Deliver Hub 内「👑 Studio OS v30.0 Apex 完全認定スイート (#140)」タブ、MCP `certify_studio_os_v30_apex` ツール（第 30 ドメイン `v300_hdr_branch_regression_apex`・**全 184 MCP ツール / 30 ドメイン**・**全 28 本 WGSL**）、およびゴールデン視覚回帰テスト `golden_v300_hdr_branch_regression_and_apex_certified`。

---

## ✅ 実装完了アーカイブ（v0.1〜v0.7.1）

### v0.7.1（✅ 実装済み）：v0.3〜v0.4 残課題の完全補完
- **字幕スタイル＆エフェクトチェーン プリセット管理（`presets/*.json`）＋ 影色・座布団色 RGBA ピッカー**: `TextStylePreset`（標準 4 種）・`EffectPreset::default_presets()`（標準 3 チェーン）、`ProjectFolder` 永続化 CRUD、インスペクタ 1 クリック適用/保存/右クリック削除、MCP `manage_presets`（全 44 ツール）。
- **専用インスペクタ拡充**: `FilterObject`・`GroupControl`・`AudioSpectrum` の専用編集 UI および Undo コマンド（`SetFilterObject` / `SetGroupControl` / `SetAudioSpectrum`）。
- **タイムラインショートカット補完＆マーカー編集**: `Ctrl+C`/`V`/`D`/`A`、`Backspace`（`Shift` でリップル削除）、`Home`/`End`、`EditCommand::UpdateMarker`＋ルーラークリックでのラベル＆5 色パレットその場編集、MCP `manage_markers` `update`。
- **UI 整理＆ドキュメント最新化**: 旧 Phase 1a / Phase 2 仮文言クリーンアップ、`README.md` / `CHANGELOG.md` 最新化。

### v0.7（✅ 実装済み）：上級映像表現 ＆ エコシステム拡張（#8〜#10）
- **#8 自由ベジェマスク ＆ 自動モーショントラッキング**: 3 次ベジェ閉曲線マスク `BezierMask`（加算/減算/反転/2 パスフェザー）、プレビュー頂点＆接線ハンドル直接ドラッグ、Pure-Rust 1 ポイント自動モーショントラッカー `track_point_in_scene`＋`x`/`y` キーフレーム焼き込み、MCP `set_bezier_mask`。
- **#9 WASM（WebAssembly）動的プラグインロード**: Pure-Rust・ゼロ `unsafe`・外部依存ゼロの WebAssembly 1.0 サンドボックス VM（インポート禁止・4MiB メモリ境界・フューエル上限）、`plugins/*.wasm` 500ms ホットリロード＆破損時自動ロールバック、サンプル `.wasm` 3 種ビルダー、MCP `list_or_reload_wasm_plugins`。
- **#10 AI ハイライト自動抽出 ＆ ショート動画自動切り抜き**: 音声ピーク・字幕密度・強調語・マーカーの複合スコア＋NMS 非重複抽出 `extract_highlight_candidates`、1080×1920（9:16）自動トリム＆セーフゾーン 13 文字改行リレイアウト `build_shorts_clip_scene_command`、MCP `extract_highlights`。

### v0.6（✅ 実装済み）：解説・実況・ショート動画の量産機能（#4〜#7）
- **#4 BGM 自動ダッキング＆オーディオリアクティブ**: サイドチェイン音声ダッキング `apply_sidechain_ducking`、Goertzel 対数帯域スペクトラム解析、`ItemKind::AudioSpectrum`、`AudioReactiveConfig`、MCP `set_audio_ducking`。
- **#5 台本（Markdown / CSV）→ タイムライン一括自動生成**: `parse_script_csv` / `parse_script_markdown` / `build_script_timeline_commands`、ローカル TTS 実尺連携、MCP `import_script`。
- **#6 SRT / ASS 字幕入出力 ＆ 他ソフト互換**: Pure-Rust SRT / ASS 入出力、AviUtl `.exo`（UTF-16LE 16 進日本語復号対応）インポート、OpenTimelineIO `.otio` エクスポート、MCP `import_subtitles_or_exo` / `export_subtitles_or_otio`。
- **#7 レンダーキュー（バッチ連続書き出し）**: マルチジョブ連続書き出し、9:16 縦動画自動リフレーム書き出し、1 クリック「YouTube 一括セット追加」、進捗表示・キャンセル。

### v0.5（✅ 実装済み）：日常編集の直感操作・高速プレビュー・縦動画対応（#1〜#3）
- **#1 プレビュー画面上の直接操作（Transform Gizmo ＆ ガイド線）**: 直接選択・四隅スケール・回転ハンドル・中央/セーフマージン吸着ガイド・9:16 UI 被り警告・ホイールズーム＆パン、線形空間バイリニア回転描画。
- **#2 動画デコード高速化 ＆ RAM プレビュー**: 常駐 FFmpeg ストリームデコーダ `VideoStreamDecoder`、専用ワーカースレッド 96 フレーム先読み `RamPreviewManager`、ルーラー下緑色キャッシュバー。
- **#3 シーン設定 UI・OS ネイティブファイル選択・自動保存**: `ScenePreset`（720p / 1080p / 4K / 9:16 / 1:1）＆自動リフレーム、ゼロ依存 OS ネイティブダイアログ、`backups/` 自動保存ローテーション、MCP `set_scene_settings`。

### v0.1〜v0.4（✅ 実装済み）：コア基盤 ＆ AviUtl2 / AE 実用機能群
- **v0.1〜v0.2**: 有理数タイムベース、`CommandBus`（Undo/Redo・Coalescing・`history.jsonl` 復旧）、Smart Precompose＆ハッシュ LRU キャッシュ、3D カメラ＆被写界深度、立ち絵自動口パク（PNG 差分 / PSD ネイティブ）、カスタム WGSL ホットリロード、実メディア描画＆非同期書き出し。
- **v0.3**: AviUtl2 本体実用機能 A-1〜A-6（カラーパレット・制御文字・レイヤー設定・シーンチェンジ・再生速度/逆再生/ループ・実務フィルタ）、人気プラグイン相当機能 B-1〜B-7（整列/隙間詰め/ミニマップ・フォントピッカー・音声 DSP 8 種＆LUFS・エイリアス棚・検索置換・フォルダ監視・演出プリセット）。
- **v0.4**: 無音区間自動カット（ジェットカット）、`wgpu` Ping-Pong GPU オフロード＆ヘッドレス書き出し、Claude 字幕文脈補正差分 UI＆MCP 強化、キーボードショートカット＆マーカー＆ラバーバンド選択＆リップル削除、GitHub Releases 自動配布パイプライン。
