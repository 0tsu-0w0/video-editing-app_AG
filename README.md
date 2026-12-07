# Next-Gen Hybrid Video Editor (`video-editing-app_AG`)

After Effects の**高度な表現力・アニメーション制御**、AviUtl2 の**軽快なタイムライン編集（NLE）**、そして **AI ネイティブな操作基盤（内蔵 MCP）** を単一環境で融合する Pure Rust（ゼロ `unsafe`）動画編集ソフトです。

* **仕様書 (v1.1):** [docs/spec.md](docs/spec.md)
* **アーキテクチャ設計書:** [docs/architecture.md](docs/architecture.md)
* **プラグイン＆カスタム WGSL 開発ガイド:** [docs/plugin-guide.md](docs/plugin-guide.md)
* **ロードマップ:** [docs/future_features.md](docs/future_features.md)
* **コントリビューションガイド:** [CONTRIBUTING.md](CONTRIBUTING.md)
* **変更履歴:** [CHANGELOG.md](CHANGELOG.md)

---

## 主な特徴（v14.0.0 Open Ecosystem, Autonomous Production Studio & Enterprise Scale — 全 76 ロードマップ項目 100% 達成・全 120 MCP ツール）

* **ブランドデザインシステム・スウォーム学習 AI（120 MCP）・WASM プラグイン v2・エンタープライズ互換回帰＆WCAG AAA（v14.0 新搭載）:** チャンネル/番組/企業シリーズ間で色・フォント・座布団・LUFS トークンを共有し差分プレビュー→1-Undo 一括適用＆複数 `.veproj` フォルダ一括同期できる **ブランドデザインシステム＆シリーズ管理（#73）**、過去 `.veproj` 群から平均カット尺・ギャップ・テロップ密度・8 ビン色相ヒストグラムを完全オフライン学習する **編集スタイルプロファイル＆構造化タイムラインクエリ DSL＆8×8 RGB SSIM/PSNR/Sobel 自律視覚差分検証ループ（#74・全 120 MCP ツール / 14 ドメイン）**、サンドボックス WASM 1.0 を **音声ブロック DSP ABI・映像トランジション ABI・プロシージャルジェネレータ・宣言的インスペクタ UI スキーマ・SemVer 依存解決＋SHA-256 署名オフラインパッケージ管理** へ拡張した **プラグインエコシステム v2（#75）**、および `v0.1`〜`v14.0` 全スキーマ自動マイグレーション保証・SSIM/LUFS/性能回帰 CI ゲート・**WCAG 2.1 AAA (7:1) コントラスト監査＆1-Undo 自動修正・Viénot/Brettel 色覚多様性シミュレーション（第 12 WGSL シェーダー `ACCESSIBILITY_CVD_V140_WGSL`）・WAI-ARIA マニフェスト（#76）** をすべて Pure Rust・ゼロ `unsafe`・追加外部依存ゼロで実現。
* **次世代 3D スキニング・ボリューメトリック VFX・ビジュアル WGSL エディタ・Voronoi 破砕/流体連成・OpenEXR 16-bit＆3D リライティング（v13.0）:** **glTF 2.0 / VRM 12 ボーン 4-Bone Linear Blend Skinning (LBS) ＋ 6 種 VRM BlendShape 表情モーフ・BVH/VMC 自動リターゲット・スキニング GLB 書出**、Henyey-Greenstein 前方散乱 **3D ボリューメトリック VFX**＆**ノードベース・ビジュアル WGSL シェーダーグラフ（AST→WGSL 自動生成＆Naga 検証＆`shaders/*.wgsl` ホットリロード）**、Sutherland-Hodgman 厳密凸多角形分割による **Voronoi 破砕＆ #58 Navier-Stokes 流体連成物理**、および Pure-Rust **OpenEXR 2.0 互換 16-bit Half-Float Multi-Channel 入出力＆マルチライト 3D ポストリライティング**。
* **シネマ HDR マスタリング・プロカラリストツール・統合プロ DAW・日本語縦書き＆タイポグラフィ 2.0（v12.0）:** **ST 2084 PQ (1000/4000nit) / ARIB STD-B67 HLG** トーンマッピング・MaxCLL/MaxFALL ＆ **Nit HDR Waveform**・Dolby Vision XML、**パワーウィンドウ・6×6 カラーワーパー・Kodak 2383 / Fuji 3513 フィルムプリント**、Pure-Rust Radix-2 FFT **8-Band EQ・STFT Phase Vocoder・STEM WAV＋AAF 書き出し**、および **日本語縦書き完全組版（ルビ・縦中横・JIS 禁則）・幾何学リピーター・3D ベベル押し出しテキスト**。
* **完全ゼロコピー GPU レンダリンググラフ・適応解像度 8K 再生・FastBin SHA-256 超軽量化・リアルタイムプロファイラ HUD（v11.0）:** VRAM 常駐 Ping-Pong バッファ上で連結実行する **ゼロコピー GPU グラフ（全 12 本組み込み WGSL シェーダー Naga 一括検証・決定論 CPU フォールバック付）**、EMA 適応解像度＆スマート事前レンダリング、FIPS 180-4 SHA-256 **FastBin スナップショット・Undo `Arc` 50% 省メモリ**、および **ダークガラス調プロファイラ HUD＆自動ボトルネック診断**。
* **360° 全天球＆空間 3D・2D Navier-Stokes 流体/PBD クロス物理・3D シャドウ/HDRI IBL・BVH/シルエットモキャップ・LAN 分散レンダー＆自律 AI シネマプロデューサー（v10.0）:** OverCapture / Tiny Planet / 水平ロック＆空間 3D、決定論 2D 流体＆PBD クロス＋PCF ソフトシャドウ＆HDRI IBL、`.bvh`＆シルエットモキャップ Foot Skate Locking、HMAC-SHA256 LAN 分散レンダーファーム＆自律 AI プロデューサー。
* **Tri-Workspace UX（3 空間）× 6 スタジオ Hub 統合 ＆ `Ctrl+K` ファジー検索コマンドパレット:** 「メイン編集空間」「モーション合成空間」「ノード合成空間」の **3 空間を維持** しつつ、v0.9〜v14.0 **全 76 ロードマップ機能** を制作ロール別の **6 スタジオ Hub（`Edit` / `VFX & Motion` / `Color` / `Audio` / `AI & Collab` / `Deliver`）** へ機能ゼロ欠落で完全統合。**`Ctrl+K` ファジー検索コマンドパレット**（日英・`#1`〜`#76`・MRU 優先）から全ツールへ 1 秒で到達できます。
* **内蔵 MCP ドメイン別モジュール分割（全 120 MCP ツール / 14 ドメイン・完全オフライン AI 連携）:** 内蔵 MCP サーバー（ローカル Streamable HTTP + ベアラートークン認証）をドメイン別 **14 サブモジュール群** へ体系化し、v14.0 新規 8 ツールを含む **全 120 MCP ツール** を提供。GUI・ハードウェア・AI の全操作が `CommandBus` を経由し、`Ctrl+Z` Undo/Redo・`history.jsonl` クラッシュ復旧・編集レシピ・承認ゲート・SSIM 視覚自己検査を保証。

---

## ワークスペース構成

| クレート | 役割 |
| :--- | :--- |
| `crates/core` (`ve-core`) | 有理数タイムベース、**v14.0 ブランドデザインシステム＆シリーズ管理・編集スタイル学習＆タイムライン DSL・v0.1〜v14.0 スキーママイグレーション保証＆WCAG 2.1 AAA/色覚多様性行列（`v140_ecosystem`）**、v13.0 glTF/VRM 4-Bone LBS スキニング・ボリューメトリック＆ビジュアル WGSL AST・Voronoi 破砕＆流体連成・OpenEXR 16-bit（`v130_cinema3d`）、v12.0 HDR/Power Window/DAW/縦書きルビ（`v120_studio`）、v11.0 ゼロコピー GPU プランナー・適応 8K・FastBin SHA-256・プロファイラ（`perf_engine`）、v10.0〜v0.1 全コア機能、`CommandBus`（`Arc<Project>` 50% 省メモリ Undo/Redo・クラッシュ復旧） |
| `crates/media` (`ve-media`) | FFmpeg / FFprobe 外部 CLI ラッパー（RTMP/RTMPS/SRT＋MKV ISO tee・SMPTE TC 抽出・HW デコード・常駐 `VideoStreamDecoder`・可変プロキシ・HDR10 PQ 10-bit HEVC・NVENC/QSV/AMF）、`symphonia` 音声デコード |
| `crates/audio` (`ve-audio`) | プレビュー／書き出し共通 `AudioGraph`、v12.0 統合プロ DAW（Radix-2 FFT・8-Band RBJ EQ・STFT Phase Vocoder・STEM WAV＋AAF）、オーディオ修復・ADR・5.1ch/FOA Ambisonics、ポッドキャスト自動編集、自動 BGM、Foley/SFX、AI 吹替＆音素リップシンク、DSP 18 種、LUFS・ダッキング・BPM 検出・WASAPI 出力 |
| `crates/plugin-api` (`ve-plugin-api`) | OSS 公開プラグイン API ＋ Pure-Rust ゼロ `unsafe` WebAssembly 1.0 サンドボックス VM ＆ **v14.0 プラグインエコシステム v2（音声ブロック DSP / 映像トランジション / ジェネレータ ABI・宣言的 UI スキーマ・SemVer 依存解決・SHA-256 署名オフラインパッケージ管理 `ecosystem_v2`）** |
| `crates/render` (`ve-render`) | Linear sRGB（`Rgba16Float`）+ Premultiplied Alpha 合成、**v14.0 8×8 RGB SSIM/PSNR/Sobel 視覚差分検証・色覚多様性シミュレーション＆第 12 WGSL シェーダー `ACCESSIBILITY_CVD_V140_WGSL`・エンタープライズ回帰 CI スイート（`v140_render`）**、v13.0 3D スキニング/ボリューメトリック/Voronoi/EXR リライティング、v12.0 HDR/Color Warper/縦書きルビ、v11.0 ゼロコピー GPU グラフ（全 12 本 WGSL Naga 検証）＆プロファイラ HUD、v10.0〜v0.1 全レンダラ＆ゴールデン視覚回帰テスト |
| `crates/ai` (`ve-ai`) | 自動文字起こし 3 モード（ローカル Whisper/VAD・Gemini・Claude）、Claude 字幕文脈補正、OS 資格情報ストア、課金確認ガード、TTS ファイルペア取込＆ローカル API |
| `crates/mcp` (`ve-mcp`) | 内蔵 MCP サーバー（ローカル Streamable HTTP `127.0.0.1` + 起動時ベアラートークン認証、**ドメイン別 14 サブモジュール分割構成 `crates/mcp/src/tools/`**、v14.0 新規 8 ツール含む **全 120 ツール**） |
| `crates/app` (`ve-app`) | `eframe`（`wgpu`）+ `egui_dock` デスクトップアプリ（3 空間 UI・6 スタジオ Hub 統合ウィンドウ＆`Ctrl+K` コマンドパレット・**v14.0 ブランドシステム/スウォームスタイル＆DSL/WASM v2 宣言的 UI/エンタープライズ回帰＆WCAG AAA パネル**・v13.0〜v0.1 全機能統合） |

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
