# Next-Gen Hybrid Video Editor (`video-editing-app_AG`)

After Effects の**高度な表現力・アニメーション制御**、AviUtl2 の**軽快なタイムライン編集（NLE）**、そして **AI ネイティブな操作基盤（内蔵 MCP）** を単一環境で融合する Pure Rust（ゼロ `unsafe`）動画編集ソフトです。

* **仕様書 (v1.1):** [docs/spec.md](docs/spec.md)
* **アーキテクチャ設計書:** [docs/architecture.md](docs/architecture.md)
* **プラグイン＆カスタム WGSL 開発ガイド:** [docs/plugin-guide.md](docs/plugin-guide.md)
* **ロードマップ:** [docs/future_features.md](docs/future_features.md)
* **コントリビューションガイド:** [CONTRIBUTING.md](CONTRIBUTING.md)
* **変更履歴:** [CHANGELOG.md](CHANGELOG.md)

---

## 主な特徴（v15.0.0 Hyper-Real GPU Engine, 3D Gaussian Splatting & Spatial Atmos Audio — 80/92 ロードマップ項目実装済・全 124 MCP ツール）

* **GPU プレビュー直結スワップチェーン・並列フィルムストリップ/4 段階波形ピラミッド・3DGS/NeRF・Dolby Atmos ADM BWF（v15.0 新搭載）:** CPU リードバックを撤廃する **リアルタイム GPU プレビュー直結スワップチェーン（`DirectZeroCopy` / `TripleBufferedF16`・Rgba16Float→sRGB/PQ10 ODT 第 13 WGSL シェーダー `GPU_SURFACE_PRESENT_V150_WGSL`・DMA 100% 削減・ペーシング計測 #77）**、`std::thread::scope` 並列ワーカーによる **非同期フィルムストリップサムネイル生成＆ズーム倍率連動 4 段階マルチ解像度波形ピラミッド（1×/4×/16×/64× $O(1)$ 切替 #78）**、**3D ガウシアンスプラッティング（3DGS `.ply` ASCII/Binary 入出力・EWA 楕円体ガウス α 深度ソート＆SH-L1）＆簡易 NeRF 放射輝度場ボリュームレイマーチング（#79）**、および **Dolby Atmos 互換 ITU-R BS.2076 ADM BWF（`bext`/`axml`/`chna` チャンク付き 7.1.4・5.1.2・5.1 WAV）書き出し＆最大 16 移動 3D オーディオオブジェクト空間ミキサー／バイノーラル HRTF（ITD/ILD）試聴（#80・全 124 MCP ツール / 15 ドメイン）** をすべて Pure Rust・ゼロ `unsafe`・追加外部依存ゼロで実現。
* **ブランドデザインシステム・スウォーム学習 AI・WASM プラグイン v2・エンタープライズ互換回帰＆WCAG AAA（v14.0）:** チャンネル/番組/企業シリーズ間で色・フォント・座布団・LUFS トークンを共有・差分プレビュー・1-Undo 一括適用＆フォルダ一括同期する **ブランドデザインシステム＆シリーズ管理（#73）**、ローカル編集スタイル統計学習＆構造化タイムライン DSL＆SSIM/PSNR/Sobel 視覚差分検証ループ（#74）、WASM 1.0 音声 DSP/トランジション/ジェネレータ/宣言的 UI/SemVer＋SHA-256 パッケージ管理（#75）、および `v0.1`〜`v14.0` 全互換回帰 CI ゲート＆WCAG 2.1 AAA 自動修正・色覚多様性シミュレーション（#76）。
* **次世代 3D スキニング・ボリューメトリック VFX・ビジュアル WGSL エディタ・Voronoi 破砕/流体連成・OpenEXR 16-bit＆3D リライティング（v13.0）:** glTF/VRM 12 ボーン 4-Bone LBS スキニング＋モーフ表情、Henyey-Greenstein 3D ボリューメトリック＆ノードベースビジュアル WGSL コンパイラ、Voronoi 破砕＆流体連成物理、OpenEXR 2.0 互換 16-bit Multi-Channel＆3D ポストリライティング。
* **シネマ HDR マスタリング・プロカラリストツール・統合プロ DAW・日本語縦書き＆タイポグラフィ 2.0（v12.0）:** ST 2084 PQ (1000/4000nit) / HLG・MaxCLL/MaxFALL・Dolby Vision XML、Power Window・6×6 カラーワーパー・Kodak 2383 フィルムプリント、Radix-2 FFT 8-Band EQ・STFT Phase Vocoder・STEM WAV＋AAF、日本語縦書きルビ/JIS 禁則・幾何学リピーター・3D ベベル押し出し。
* **完全ゼロコピー GPU レンダリンググラフ・適応解像度 8K 再生・FastBin SHA-256 超軽量化・リアルタイムプロファイラ HUD（v11.0）:** VRAM 常駐 Ping-Pong WGSL Compute（全 13 本組み込み WGSL Naga 一括検証・決定論 CPU フォールバック付）、EMA 適応解像度＆スマート事前レンダリング、FIPS 180-4 SHA-256 FastBin・Undo `Arc` 50% 省メモリ、ダークガラス調プロファイラ HUD。
* **Tri-Workspace UX（3 空間）× 6 スタジオ Hub 統合 ＆ `Ctrl+K` ファジー検索コマンドパレット:** 「メイン編集空間」「モーション合成空間」「ノード合成空間」の **3 空間を維持** しつつ、v0.9〜v15.0 **全 80 ロードマップ実装機能** を制作ロール別の **6 スタジオ Hub（`Edit` / `VFX & Motion` / `Color` / `Audio` / `AI & Collab` / `Deliver`）** へ機能ゼロ欠落で完全統合。**`Ctrl+K` ファジー検索コマンドパレット**（日英・`#1`〜`#80`・MRU 優先）から全ツールへ 1 秒で到達できます。
* **内蔵 MCP ドメイン別モジュール分割（全 124 MCP ツール / 15 ドメイン・完全オフライン AI 連携）:** 内蔵 MCP サーバー（ローカル Streamable HTTP + ベアラートークン認証）をドメイン別 **15 サブモジュール群** へ体系化し、v15.0 新規 4 ツールを含む **全 124 MCP ツール** を提供。GUI・ハードウェア・AI の全操作が `CommandBus` を経由し、`Ctrl+Z` Undo/Redo・`history.jsonl` クラッシュ復旧・承認ゲート・SSIM 視覚自己検査を保証。

---

## ワークスペース構成

| クレート | 役割 |
| :--- | :--- |
| `crates/core` (`ve-core`) | 有理数タイムベース、**v15.0 GPU Surface 直結設定・4 段階波形ピラミッド・3DGS `.ply` 入出力・Dolby Atmos ADM BWF (`bext`/`axml`/`chna`)（`v150_hyperreal`）**、v14.0 ブランドシステム/DSL/WCAG/マイグレーション（`v140_ecosystem`）、v13.0〜v0.1 全コア機能、`CommandBus`（`Arc<Project>` 50% 省メモリ Undo/Redo・クラッシュ復旧） |
| `crates/media` (`ve-media`) | FFmpeg / FFprobe 外部 CLI ラッパー（RTMP/RTMPS/SRT＋MKV ISO tee・SMPTE TC 抽出・HW デコード・常駐 `VideoStreamDecoder`・可変プロキシ・HDR10 PQ 10-bit HEVC・NVENC/QSV/AMF）、`symphonia` 音声デコード |
| `crates/audio` (`ve-audio`) | プレビュー／書き出し共通 `AudioGraph`、**v15.0 Dolby Atmos 互換 ADM BWF 7.1.4/5.1.2/5.1 VBAP＋最大 16 移動 3D オブジェクト＆バイノーラル HRTF モニタ（`atmos_mixer`）**、v12.0 統合プロ DAW（FFT/8-Band EQ/Phase Vocoder/STEM+AAF）、オーディオ修復・ADR・5.1ch/FOA Ambisonics、ポッドキャスト、自動 BGM、Foley/SFX、AI 吹替、DSP 18 種、WASAPI 出力 |
| `crates/plugin-api` (`ve-plugin-api`) | OSS 公開プラグイン API ＋ Pure-Rust ゼロ `unsafe` WebAssembly 1.0 サンドボックス VM ＆ v14.0 プラグインエコシステム v2（音声 DSP / トランジション / ジェネレータ / 宣言的 UI / SemVer / SHA-256 パッケージ管理 `ecosystem_v2`） |
| `crates/render` (`ve-render`) | Linear sRGB（`Rgba16Float`）+ Premultiplied Alpha 合成、**v15.0 第 13 WGSL シェーダー `GPU_SURFACE_PRESENT_V150_WGSL`・`std::thread::scope` 並列フィルムストリップ・3DGS EWA 楕円体ガウス α ソート＆簡易 NeRF レイマーチ（`v150_render`）**、v14.0 SSIM/CVD/エンタープライズ回帰 CI、v13.0〜v0.1 全レンダラ（全 13 本 WGSL Naga 検証済）＆ゴールデン視覚回帰テスト |
| `crates/ai` (`ve-ai`) | 自動文字起こし 3 モード（ローカル Whisper/VAD・Gemini・Claude）、Claude 字幕文脈補正、OS 資格情報ストア、課金確認ガード、TTS ファイルペア取込＆ローカル API |
| `crates/mcp` (`ve-mcp`) | 内蔵 MCP サーバー（ローカル Streamable HTTP `127.0.0.1` + 起動時ベアラートークン認証、**ドメイン別 15 サブモジュール分割構成 `crates/mcp/src/tools/`**、v15.0 新規 4 ツール含む **全 124 ツール**） |
| `crates/app` (`ve-app`) | `eframe`（`wgpu`）+ `egui_dock` デスクトップアプリ（3 空間 UI・6 スタジオ Hub 統合ウィンドウ＆`Ctrl+K` コマンドパレット・**v15.0 GPU 直結/フィルムストリップ＆波形ピラミッド/3DGS＆NeRF/Dolby Atmos ADM レーダーパネル**・v14.0〜v0.1 全機能統合） |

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
