# Next-Gen Hybrid Video Editor (`video-editing-app_AG`)

After Effects の**高度な表現力・アニメーション制御**、AviUtl2 の**軽快なタイムライン編集（NLE）**、そして **AI ネイティブな操作基盤（内蔵 MCP）** を単一環境で融合する Pure Rust（ゼロ `unsafe`）動画編集ソフトです。

* **仕様書 (v1.1):** [docs/spec.md](docs/spec.md)
* **アーキテクチャ設計書:** [docs/architecture.md](docs/architecture.md)
* **プラグイン＆カスタム WGSL 開発ガイド:** [docs/plugin-guide.md](docs/plugin-guide.md)
* **ロードマップ:** [docs/future_features.md](docs/future_features.md)
* **コントリビューションガイド:** [CONTRIBUTING.md](CONTRIBUTING.md)
* **変更履歴:** [CHANGELOG.md](CHANGELOG.md)

---

## 主な特徴（v26.0.0 Studio OS Ultra — ロードマップ全 124/124 項目 100% 完了・全 168 MCP ツール / 26 ドメイン・全 24 WGSL）

* **24/7 無停止 SCTE-35 プレイアウト・LTO/LTFS Vault 2.0・全 24 WGSL マイクロベンチ・Studio OS v26.0 完全認定（v26.0 新搭載 — 124/124 完全達成）:** ANSI/SCTE-35 広告挿入バイナリセクション（MPEG-2 CRC-32 検証付）と障害時フェイルセーフ緊急スレートを備え **第 24 本目の組み込み WGSL Compute シェーダー `PLAYOUT_SCTE35_V260_WGSL`** を統合した **24/7 無停止オートメーション・プレイアウト（#121）**、LTO-8/9/10 テープ向けに 512B POSIX USTAR TAR ヘッダ群・LTFS Index v2.5 XML マニフェスト・冗長パリティを検証生成する **LTO/LTFS コールドアーカイブ Vault 2.0（#122）**、1080p/4K/8K で全 24 本 WGSL を一括 Naga 検証＆帯域トレースする **統合マイクロベンチマーク（#123）**、および 124/124・168 MCP / 26 ドメイン・24 WGSL・ゼロ `unsafe` を自己認証する **Studio OS v26.0 Ultra 完全認定スイート（#124）** を Pure Rust・ゼロ `unsafe`・追加外部依存ゼロで実装。
* **マルチカメラ ColorChecker 24 自動カラーマッチ AI・ローリングシャッター補正・MIDI 2.0/Mackie HUI サーフェス 3.0・マルチリージョン自動ローカライズ（v25.0）:** ColorChecker 24 パッチ 3×3 CCM＋`.cube` 3D LUT＆第 23 WGSL `COLORCHECKER_CCM_V250_WGSL`（#117）、CMOS ローリングシャッター＆ブリージング補正（#118）、MIDI 2.0 UMP / Mackie HUI / EuCon モーターフェーダー（#119）、マルチリージョン自動ローカライズ・パッケージャ（#120）。
* **Pure-Rust Alembic/FBX ASCII 往復・4/9/16 マルチビュー監視ウォール・2D/3D タイポグラフィ物理・EBU-TT-D / TTML / IMSC 1.1 放送字幕（v24.0）:** FBX 7.4/Alembic ASCII 3D 往復（#113）、第 22 WGSL `MULTIVIEW_WALL_V240_WGSL` 搭載 4/9/16 マルチビュー監視ウォール（#114）、プロシージャルタイポグラフィ物理（#115）、EBU-TT-D / IMSC 1.1 / TTML2 放送字幕（#116）。
* **Spatial Video (MV-HEVC)・OpenColorIO v2 / ACES 2.0 DRT・オフライン 4-Stem 音楽分離ミキサー・プロ映画ラボ（v23.0）:** MV-HEVC 視差＆コンフォート最適化＆第 21 WGSL `SPATIAL_STEREO_V230_WGSL`（#109）、`.ocio` v2.3 往復＋ACES 2.0 JMh DRT（#110）、4-Stem 音楽分離ミキサー（#111）、16mm/35mm/65mm 乳剤グレイン・ハレーション・ゲートウィーブ（#112）。
* **Pure-Rust OpenUSD（`.usda`）・マルチエピソード番組バイブル AI・`.vepatch` 差分パッチ＆3-Way 競合解決・Studio OS 統合診断コンソール（v22.0）:** OpenUSD ASCII (`.usda`) 往復＆3D ワイヤーフレーム（#105）、シリーズ一貫性監査 AI＆1-Undo 自動修正（#106）、最小バイナリ差分パッチ `.vepatch`（SHA-256 厳格検証付き）＆3-Way 競合解決（#107）、および第 20 WGSL `STUDIO_OS_DIAGNOSTIC_V220_WGSL`＆Studio OS 統合診断コンソール（#108）。
* **分散型 LAN GPU レンダーファブリック・リアルタイム AR ライブスタジオ・双方向 DMX512/OSC/MIDI/LTC 同期・Pro QC スコープ群（v21.0）:** 4K/8K タイル分割・耐障害再割当＆SHA-256 結合検証（#101）、クロマキー不要前景分離＋3D 仮想セット＆第 19 WGSL（#102）、Art-Net 530B DMX512・OSC・MIDI CC・SMPTE 12M LTC 48kHz（#103）、CIE 1931 xy ガモット・3D LUT・位相相関・4x True Peak QC スコープ群（#104）。
* **固有画像分解再ライティング・4DGS ボリューメトリック彫刻/再生・物理音響レイトレーシング IR＆ドップラー・一括 QA オートパイロット（v20.0）:** 第 18 WGSL `INTRINSIC_RELIGHT_V200_WGSL`＆仮想 3 点再照明（#97）、4DGS 非破壊彫刻＆SH 色補正（#98）、3D 鏡像法両耳 IR＆物理ドップラー（#99）、ITU-R BT.1702 光過敏/黒味/True Peak/リップシンク一括監査＆1-Undo 自動修正（#100）。
* **Optical Flow 2.0・ICVFX LED ウォール・プロシージャル Foley 48kHz・ゼロ知識 C2PA 風来歴証明（v19.0）:** マルチスケール双方向 Horn-Schunck 密フロー＆第 17 WGSL（#93）、ICVFX LED ウォール視差錐台＆モアレ低減＆Genlock 位相診断（#94）、48kHz 物理モデリング Foley 合成（#95）、ソルト付き SHA-256 マークル木選択的開示来歴証明（#96）。
* **自律マルチカム監督 AI・プロシージャル 3D 世界/気象/群衆・SMPTE DCP/IMF マスタリング・耐量子 50 年アーカイブ（v18.0）:** 感情曲線ペーシング＆ピーク B-Roll 挿入（#89）、日英プロンプト対応 fBm 地形・気象・Boids 群衆（#90）、第 16 WGSL（CIE XYZ D65 12-bit）＆SMPTE CPL/PKL/ASSETMAP XML（#91）、耐量子 WOTS+ (SHA-256) 署名＆GF(2^8) Reed-Solomon 自己修復パリティ 50 年アーカイブ（#92）。
* **NDI / SMPTE ST 2110 LAN 低遅延バス・ライブ多言語字幕翻訳＆焼込・P2P E2EE 同期＆音声通話・Euphonix/Tangent カラーパネル（v17.0）:** PTP IEEE 1588-2008・CRC-32・SDP ＆ 第 15 WGSL（#85）、オフライン用語集ライブ多言語翻訳＆WebVTT（#86）、ChaCha20+HMAC-SHA256 E2EE 差分チャンク＆μ-law LAN 通話（#87）、Tangent XML＆EuCon LED カラーパネルマッピング（#88）。
* **ローカル AI インペインティング＆ロトマット 2.0・Deep Compositing・6DoF SLAM＆AR オクルージョン・Camera RAW / CinemaDNG デベイヤ（v16.0）:** 完全オフラインの動画オブジェクト除去インペインティング＆ロトマット 2.0（#81）、Beer-Lambert 厳密体積分割＆`.vedeep` 入出力の Deep Compositing（#82）、6DoF SLAM カメラ追跡＆AR 深度オクルージョン（#83）、5×5 Malvar-He-Cutler デベイヤ（第 14 WGSL）＆CinemaDNG 入出力（#84）。
* **GPU プレビュー直結スワップチェーン・並列フィルムストリップ/4 段階波形ピラミッド・3DGS/NeRF・Dolby Atmos ADM BWF（v15.0）:** Direct Zero-Copy Surface Present（全 24 本組み込み WGSL Naga 一括検証）、`std::thread::scope` 並列フィルムストリップ＆4 段階波形ピラミッド、3DGS `.ply` EWA 楕円体ガウス α ソート＆簡易 NeRF レイマーチ、Dolby Atmos 互換 ADM BWF (`bext`/`axml`/`chna`) 7.1.4/5.1.2 ＆ バイノーラル HRTF モニタ。
* **Tri-Workspace UX（3 空間）× 6 スタジオ Hub 統合 ＆ `Ctrl+K` ファジー検索コマンドパレット:** 「メイン編集空間」「モーション合成空間」「ノード合成空間」の **3 空間を維持** しつつ、v0.9〜v26.0 **全 124/124 ロードマップ機能** を制作ロール別の **6 スタジオ Hub（`Edit` / `VFX & Motion` / `Color` / `Audio` / `AI & Collab` / `Deliver`）** へ機能ゼロ欠落で完全統合。**`Ctrl+K` ファジー検索コマンドパレット**（日英・`#1`〜`#124`・MRU 優先）から全ツールへ 1 秒で到達できます。
* **内蔵 MCP ドメイン別モジュール分割（全 168 MCP ツール / 26 ドメイン・完全オフライン AI 連携）:** 内蔵 MCP サーバー（ローカル Streamable HTTP + ベアラートークン認証）をドメイン別 **26 サブモジュール群** へ体系化し、v26.0 新規 4 ツールを含む **全 168 MCP ツール** を提供。GUI・ハードウェア・AI の全操作が `CommandBus` を経由し、`Ctrl+Z` Undo/Redo・`history.jsonl` クラッシュ復旧・承認ゲート・SSIM 視覚自己検査を保証。

---

## ワークスペース構成

| クレート | 役割 |
| :--- | :--- |
| `crates/core` (`ve-core`) | 有理数タイムベース、**v26.0 24/7 SCTE-35 プレイアウト・LTO/LTFS Vault 2.0・全 24 WGSL ベンチ・Studio OS v26.0 完全認定（`v260_playout_lto_bench_certified`）**、v25.0〜v0.1 全コア機能、`CommandBus`（`Arc<Project>` 50% 省メモリ Undo/Redo・クラッシュ復旧） |
| `crates/media` (`ve-media`) | FFmpeg / FFprobe 外部 CLI ラッパー（RTMP/RTMPS/SRT＋MKV ISO tee・SMPTE TC 抽出・HW デコード・常駐 `VideoStreamDecoder`・可変プロキシ・HDR10 PQ 10-bit HEVC・NVENC/QSV/AMF）、`symphonia` 音声デコード |
| `crates/audio` (`ve-audio`) | プレビュー／書き出し共通 `AudioGraph`、v15.0 Dolby Atmos 互換 ADM BWF 7.1.4/5.1.2/5.1 VBAP＋最大 16 移動 3D オブジェクト＆バイノーラル HRTF モニタ（`atmos_mixer`）、v12.0 統合プロ DAW（FFT/8-Band EQ/Phase Vocoder/STEM+AAF）、オーディオ修復・ADR・5.1ch/FOA Ambisonics、ポッドキャスト、自動 BGM、Foley/SFX、AI 吹替、DSP 18 種、WASAPI 出力 |
| `crates/plugin-api` (`ve-plugin-api`) | OSS 公開プラグイン API ＋ Pure-Rust ゼロ `unsafe` WebAssembly 1.0 サンドボックス VM ＆ v14.0 プラグインエコシステム v2（音声 DSP / トランジション / ジェネレータ / 宣言的 UI / SemVer / SHA-256 パッケージ管理 `ecosystem_v2`） |
| `crates/render` (`ve-render`) | Linear sRGB（`Rgba16Float`）+ Premultiplied Alpha 合成、**v26.0 第 24 WGSL シェーダー `PLAYOUT_SCTE35_V260_WGSL`・24/7 SCTE-35 プレイアウト・LTFS Vault/ベンチ/認定シール HUD（`v260_render`）**、v25.0〜v0.1 全レンダラ（全 24 本 WGSL Naga 検証済）＆ゴールデン視覚回帰テスト |
| `crates/ai` (`ve-ai`) | 自動文字起こし 3 モード（ローカル Whisper/VAD・Gemini・Claude）、Claude 字幕文脈補正、OS 資格情報ストア、課金確認ガード、TTS ファイルペア取込＆ローカル API |
| `crates/mcp` (`ve-mcp`) | 内蔵 MCP サーバー（ローカル Streamable HTTP `127.0.0.1` + 起動時ベアラートークン認証、**ドメイン別 26 サブモジュール分割構成 `crates/mcp/src/tools/`**、v26.0 新規 4 ツール含む **全 168 ツール**） |
| `crates/app` (`ve-app`) | `eframe`（`wgpu`）+ `egui_dock` デスクトップアプリ（3 空間 UI・6 スタジオ Hub 統合ウィンドウ＆`Ctrl+K` コマンドパレット・**v26.0 SCTE-35 プレイアウト・LTO/LTFS・24 WGSL ベンチ・完全認定パネル**・v25.0〜v0.1 全機能統合） |

---

## ビルド・テスト・実行

```bash
# フォーマット・静的解析・全テスト（CI と同一）
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# デスクトップアプリ起動（Windows 11 / macOS / Linux、FFmpeg が PATH に必要）
cargo run -p ve-app
```

> **マルチ OS 配布バイナリ:** タグ（`v*`）プッシュ時は GitHub Actions（`.github/workflows/release.yml`）により Windows 11 x64（ZIP + `winget` マニフェスト）、macOS Universal（`.app` Bundle）、Linux x64（`.tar.gz` + `AppDir`）が SHA-256 チェックサム付きで GitHub Releases へ自動生成されます。

## ライセンス

本リポジトリのソースコードは **MIT OR Apache-2.0** のデュアルライセンスで公開しています（[LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)）。
GPL 汚染を避けるため、FFmpeg は外部 CLI サイドカーとして本体から分離しています。
