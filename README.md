# Next-Gen Hybrid Video Editor (`video-editing-app_AG`)

After Effects の**高度な表現力・アニメーション制御**、AviUtl2 の**軽快なタイムライン編集（NLE）**、そして **AI ネイティブな操作基盤（内蔵 MCP）** を単一環境で融合する Pure Rust（ゼロ `unsafe`）動画編集ソフトです。

* **仕様書 (v1.1):** [docs/spec.md](docs/spec.md)
* **アーキテクチャ設計書:** [docs/architecture.md](docs/architecture.md)
* **プラグイン＆カスタム WGSL 開発ガイド:** [docs/plugin-guide.md](docs/plugin-guide.md)
* **ロードマップ:** [docs/future_features.md](docs/future_features.md)
* **コントリビューションガイド:** [CONTRIBUTING.md](CONTRIBUTING.md)
* **変更履歴:** [CHANGELOG.md](CHANGELOG.md)

---

## 主な特徴（v17.0.0 Pro Broadcast, Live Motion & Cloud-Free Mesh — 88/92 ロードマップ項目実装済・全 132 MCP ツール）

* **NDI / SMPTE ST 2110 LAN 低遅延バス・ライブ多言語字幕翻訳＆焼込・P2P E2EE 同期＆音声通話・Euphonix/Tangent カラーパネル（v17.0 新搭載）:** PTP IEEE 1588-2008 ゲンロック同期・CRC-32 フレームパケット・RFC 4566 SDP マニフェストおよび **第 15 本目の組み込み WGSL シェーダー `BROADCAST_YUV_PACK_V170_WGSL`**（BT.709/BT.2020 リーガルレンジ 10-bit Y'CbCr 4:2:2 UYVY パック）を備えた **ブロードキャスト LAN バス（#85）**、オフライン用語集＋放送辞書で多言語同時焼込＆配信先別 WebVTT を出力する **ライブ字幕リアルタイム翻訳＆多言語焼込配信（#86）**、Pure-Rust ChaCha20+HMAC-SHA256 E2EE 差分チャンク同期・共同編集者ライブカーソル・G.711 μ-law LAN 音声通話＆VAD を備えた **クラウドレス P2P メッシュ協働（#87）**、および 3-Way トラックボール／リング／ダイヤル入力を 1-Undo `SceneColorGrade` へ反映し Tangent XML＆EuCon LED 返送を生成する **ハードウェアカラーパネルマッピング（#88・全 132 MCP ツール / 17 ドメイン）** をすべて Pure Rust・ゼロ `unsafe`・追加外部依存ゼロで実現。
* **ローカル AI インペインティング＆ロトマット 2.0・Deep Compositing・6DoF SLAM＆AR オクルージョン・Camera RAW / CinemaDNG デベイヤ（v16.0）:** 完全オフラインの動画オブジェクト除去インペインティング＆ロトマット 2.0（#81）、Beer-Lambert 厳密体積分割＆`.vedeep` 入出力の Deep Compositing（#82）、6DoF SLAM カメラ追跡＆AR 深度オクルージョン（#83）、5×5 Malvar-He-Cutler デベイヤ（第 14 WGSL）＆CinemaDNG 入出力（#84）。
* **GPU プレビュー直結スワップチェーン・並列フィルムストリップ/4 段階波形ピラミッド・3DGS/NeRF・Dolby Atmos ADM BWF（v15.0）:** Direct Zero-Copy Surface Present（全 15 本組み込み WGSL Naga 一括検証）、`std::thread::scope` 並列フィルムストリップ＆4 段階波形ピラミッド、3DGS `.ply` EWA 楕円体ガウス α ソート＆簡易 NeRF レイマーチ、Dolby Atmos 互換 ADM BWF (`bext`/`axml`/`chna`) 7.1.4/5.1.2 ＆ バイノーラル HRTF モニタ。
* **ブランドデザインシステム・スウォーム学習 AI・WASM プラグイン v2・エンタープライズ互換回帰＆WCAG AAA（v14.0）:** チャンネル/番組/企業シリーズ間のブランドトークン共有＆フォルダ一括同期、ローカル編集スタイル統計学習＆構造化タイムライン DSL＆SSIM/PSNR/Sobel 視覚差分検証ループ、WASM 1.0 音声 DSP/トランジション/ジェネレータ/宣言的 UI/SemVer＋SHA-256 パッケージ管理、および `v0.1`〜`v14.0` 全互換回帰 CI ゲート＆WCAG 2.1 AAA / 色覚多様性シミュレーション。
* **次世代 3D スキニング・ボリューメトリック VFX・ビジュアル WGSL エディタ・Voronoi 破砕/流体連成・OpenEXR 16-bit＆3D リライティング（v13.0）:** glTF/VRM 12 ボーン 4-Bone LBS スキニング＋モーフ表情、Henyey-Greenstein 3D ボリューメトリック＆ノードベースビジュアル WGSL コンパイラ、Voronoi 破砕＆流体連成物理、OpenEXR 2.0 互換 16-bit Multi-Channel＆3D ポストリライティング。
* **Tri-Workspace UX（3 空間）× 6 スタジオ Hub 統合 ＆ `Ctrl+K` ファジー検索コマンドパレット:** 「メイン編集空間」「モーション合成空間」「ノード合成空間」の **3 空間を維持** しつつ、v0.9〜v17.0 **全 88 ロードマップ実装機能** を制作ロール別の **6 スタジオ Hub（`Edit` / `VFX & Motion` / `Color` / `Audio` / `AI & Collab` / `Deliver`）** へ機能ゼロ欠落で完全統合。**`Ctrl+K` ファジー検索コマンドパレット**（日英・`#1`〜`#88`・MRU 優先）から全ツールへ 1 秒で到達できます。
* **内蔵 MCP ドメイン別モジュール分割（全 132 MCP ツール / 17 ドメイン・完全オフライン AI 連携）:** 内蔵 MCP サーバー（ローカル Streamable HTTP + ベアラートークン認証）をドメイン別 **17 サブモジュール群** へ体系化し、v17.0 新規 4 ツールを含む **全 132 MCP ツール** を提供。GUI・ハードウェア・AI の全操作が `CommandBus` を経由し、`Ctrl+Z` Undo/Redo・`history.jsonl` クラッシュ復旧・承認ゲート・SSIM 視覚自己検査を保証。

---

## ワークスペース構成

| クレート | 役割 |
| :--- | :--- |
| `crates/core` (`ve-core`) | 有理数タイムベース、**v17.0 NDI/ST2110 LAN バス（PTP/SDP/CRC-32）・ライブ多言語字幕＆WebVTT・P2P E2EE（ChaCha20+HMAC-SHA256）差分同期＆μ-law 通話・Euphonix/Tangent カラーパネル（`v170_broadcast_mesh`）**、v16.0 AI インペインティング/Deep/SLAM/Camera RAW（`v160_cinema_vfx`）、v15.0〜v0.1 全コア機能、`CommandBus`（`Arc<Project>` 50% 省メモリ Undo/Redo・クラッシュ復旧） |
| `crates/media` (`ve-media`) | FFmpeg / FFprobe 外部 CLI ラッパー（RTMP/RTMPS/SRT＋MKV ISO tee・SMPTE TC 抽出・HW デコード・常駐 `VideoStreamDecoder`・可変プロキシ・HDR10 PQ 10-bit HEVC・NVENC/QSV/AMF）、`symphonia` 音声デコード |
| `crates/audio` (`ve-audio`) | プレビュー／書き出し共通 `AudioGraph`、v15.0 Dolby Atmos 互換 ADM BWF 7.1.4/5.1.2/5.1 VBAP＋最大 16 移動 3D オブジェクト＆バイノーラル HRTF モニタ（`atmos_mixer`）、v12.0 統合プロ DAW（FFT/8-Band EQ/Phase Vocoder/STEM+AAF）、オーディオ修復・ADR・5.1ch/FOA Ambisonics、ポッドキャスト、自動 BGM、Foley/SFX、AI 吹替、DSP 18 種、WASAPI 出力 |
| `crates/plugin-api` (`ve-plugin-api`) | OSS 公開プラグイン API ＋ Pure-Rust ゼロ `unsafe` WebAssembly 1.0 サンドボックス VM ＆ v14.0 プラグインエコシステム v2（音声 DSP / トランジション / ジェネレータ / 宣言的 UI / SemVer / SHA-256 パッケージ管理 `ecosystem_v2`） |
| `crates/render` (`ve-render`) | Linear sRGB（`Rgba16Float`）+ Premultiplied Alpha 合成、**v17.0 第 15 WGSL シェーダー `BROADCAST_YUV_PACK_V170_WGSL`・SMPTE ST 2110 UYVY422 パック・放送 HUD・多言語焼込字幕・P2P ピアカーソル・カラーパネル 3-Way HUD（`v170_render`）**、v16.0〜v0.1 全レンダラ（全 15 本 WGSL Naga 検証済）＆ゴールデン視覚回帰テスト |
| `crates/ai` (`ve-ai`) | 自動文字起こし 3 モード（ローカル Whisper/VAD・Gemini・Claude）、Claude 字幕文脈補正、OS 資格情報ストア、課金確認ガード、TTS ファイルペア取込＆ローカル API |
| `crates/mcp` (`ve-mcp`) | 内蔵 MCP サーバー（ローカル Streamable HTTP `127.0.0.1` + 起動時ベアラートークン認証、**ドメイン別 17 サブモジュール分割構成 `crates/mcp/src/tools/`**、v17.0 新規 4 ツール含む **全 132 ツール**） |
| `crates/app` (`ve-app`) | `eframe`（`wgpu`）+ `egui_dock` デスクトップアプリ（3 空間 UI・6 スタジオ Hub 統合ウィンドウ＆`Ctrl+K` コマンドパレット・**v17.0 NDI/ST2110 バス / ライブ多言語字幕 / P2P E2EE 通話 / カラーパネル連携パネル**・v16.0〜v0.1 全機能統合） |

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
