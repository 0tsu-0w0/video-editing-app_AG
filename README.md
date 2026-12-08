# Next-Gen Hybrid Video Editor (`video-editing-app_AG`)

After Effects の**高度な表現力・アニメーション制御**、AviUtl2 の**軽快なタイムライン編集（NLE）**、そして **AI ネイティブな操作基盤（内蔵 MCP）** を単一環境で融合する Pure Rust（ゼロ `unsafe`）動画編集ソフトです。

* **仕様書 (v1.1):** [docs/spec.md](docs/spec.md)
* **アーキテクチャ設計書:** [docs/architecture.md](docs/architecture.md)
* **プラグイン＆カスタム WGSL 開発ガイド:** [docs/plugin-guide.md](docs/plugin-guide.md)
* **ロードマップ:** [docs/future_features.md](docs/future_features.md)
* **コントリビューションガイド:** [CONTRIBUTING.md](CONTRIBUTING.md)
* **変更履歴:** [CHANGELOG.md](CHANGELOG.md)

---

## 主な特徴（v16.0.0 Cinema VFX Studio Pro — 84/92 ロードマップ項目実装済・全 128 MCP ツール）

* **ローカル AI インペインティング＆ロトマット 2.0・Deep Compositing・6DoF SLAM＆AR オクルージョン・Camera RAW / CinemaDNG デベイヤ（v16.0 新搭載）:** 完全オフラインの 8 方向周囲パッチ補完による **動画オブジェクト除去インペインティング＆トリマップ＋髪の毛/半透明境界最適化＆スピル抑制ロトマット 2.0（#81）**、OpenEXR Deep 準拠の Beer-Lambert 体積重なり厳密分割と `.vedeep` バイナリ入出力を備えた **マルチレイヤー Deep Compositing（#82）**、疎 3D 特徴点＋地面平面フィッティング＋1-Undo 軌跡ベイク＆前景深度遮蔽を行う **6DoF SLAM カメラトラッキング＆AR オクルージョン合成（#83）**、および 12/14/16-bit Bayer 4 配列からの **5×5 Malvar-He-Cutler デベイヤ（第 14 WGSL シェーダー `RAW_DEBAYER_V160_WGSL`）・CinemaDNG TIFF/IFD 入出力・WB/EV/ハイライト復元/ACEScg 3×3 現像パイプライン（#84・全 128 MCP ツール / 16 ドメイン）** をすべて Pure Rust・ゼロ `unsafe`・追加外部依存ゼロで実現。
* **GPU プレビュー直結スワップチェーン・並列フィルムストリップ/4 段階波形ピラミッド・3DGS/NeRF・Dolby Atmos ADM BWF（v15.0）:** Direct Zero-Copy Surface Present（全 14 本組み込み WGSL Naga 一括検証）、`std::thread::scope` 並列フィルムストリップ＆4 段階波形ピラミッド、3DGS `.ply` EWA 楕円体ガウス α ソート＆簡易 NeRF レイマーチ、Dolby Atmos 互換 ADM BWF (`bext`/`axml`/`chna`) 7.1.4/5.1.2 ＆ バイノーラル HRTF モニタ。
* **ブランドデザインシステム・スウォーム学習 AI・WASM プラグイン v2・エンタープライズ互換回帰＆WCAG AAA（v14.0）:** チャンネル/番組/企業シリーズ間のブランドトークン共有＆フォルダ一括同期、ローカル編集スタイル統計学習＆構造化タイムライン DSL＆SSIM/PSNR/Sobel 視覚差分検証ループ、WASM 1.0 音声 DSP/トランジション/ジェネレータ/宣言的 UI/SemVer＋SHA-256 パッケージ管理、および `v0.1`〜`v14.0` 全互換回帰 CI ゲート＆WCAG 2.1 AAA / 色覚多様性シミュレーション。
* **次世代 3D スキニング・ボリューメトリック VFX・ビジュアル WGSL エディタ・Voronoi 破砕/流体連成・OpenEXR 16-bit＆3D リライティング（v13.0）:** glTF/VRM 12 ボーン 4-Bone LBS スキニング＋モーフ表情、Henyey-Greenstein 3D ボリューメトリック＆ノードベースビジュアル WGSL コンパイラ、Voronoi 破砕＆流体連成物理、OpenEXR 2.0 互換 16-bit Multi-Channel＆3D ポストリライティング。
* **Tri-Workspace UX（3 空間）× 6 スタジオ Hub 統合 ＆ `Ctrl+K` ファジー検索コマンドパレット:** 「メイン編集空間」「モーション合成空間」「ノード合成空間」の **3 空間を維持** しつつ、v0.9〜v16.0 **全 84 ロードマップ実装機能** を制作ロール別の **6 スタジオ Hub（`Edit` / `VFX & Motion` / `Color` / `Audio` / `AI & Collab` / `Deliver`）** へ機能ゼロ欠落で完全統合。**`Ctrl+K` ファジー検索コマンドパレット**（日英・`#1`〜`#84`・MRU 優先）から全ツールへ 1 秒で到達できます。
* **内蔵 MCP ドメイン別モジュール分割（全 128 MCP ツール / 16 ドメイン・完全オフライン AI 連携）:** 内蔵 MCP サーバー（ローカル Streamable HTTP + ベアラートークン認証）をドメイン別 **16 サブモジュール群** へ体系化し、v16.0 新規 4 ツールを含む **全 128 MCP ツール** を提供。GUI・ハードウェア・AI の全操作が `CommandBus` を経由し、`Ctrl+Z` Undo/Redo・`history.jsonl` クラッシュ復旧・承認ゲート・SSIM 視覚自己検査を保証。

---

## ワークスペース構成

| クレート | 役割 |
| :--- | :--- |
| `crates/core` (`ve-core`) | 有理数タイムベース、**v16.0 AI インペインティング＆ロトマット 2.0・Deep Compositing (`.vedeep`)・6DoF SLAM ＆ 地面平面・Camera RAW/CinemaDNG 5×5 デベイヤ（`v160_cinema_vfx`）**、v15.0 GPU Surface/波形ピラミッド/3DGS/Dolby Atmos ADM（`v150_hyperreal`）、v14.0〜v0.1 全コア機能、`CommandBus`（`Arc<Project>` 50% 省メモリ Undo/Redo・クラッシュ復旧） |
| `crates/media` (`ve-media`) | FFmpeg / FFprobe 外部 CLI ラッパー（RTMP/RTMPS/SRT＋MKV ISO tee・SMPTE TC 抽出・HW デコード・常駐 `VideoStreamDecoder`・可変プロキシ・HDR10 PQ 10-bit HEVC・NVENC/QSV/AMF）、`symphonia` 音声デコード |
| `crates/audio` (`ve-audio`) | プレビュー／書き出し共通 `AudioGraph`、v15.0 Dolby Atmos 互換 ADM BWF 7.1.4/5.1.2/5.1 VBAP＋最大 16 移動 3D オブジェクト＆バイノーラル HRTF モニタ（`atmos_mixer`）、v12.0 統合プロ DAW（FFT/8-Band EQ/Phase Vocoder/STEM+AAF）、オーディオ修復・ADR・5.1ch/FOA Ambisonics、ポッドキャスト、自動 BGM、Foley/SFX、AI 吹替、DSP 18 種、WASAPI 出力 |
| `crates/plugin-api` (`ve-plugin-api`) | OSS 公開プラグイン API ＋ Pure-Rust ゼロ `unsafe` WebAssembly 1.0 サンドボックス VM ＆ v14.0 プラグインエコシステム v2（音声 DSP / トランジション / ジェネレータ / 宣言的 UI / SemVer / SHA-256 パッケージ管理 `ecosystem_v2`） |
| `crates/render` (`ve-render`) | Linear sRGB（`Rgba16Float`）+ Premultiplied Alpha 合成、**v16.0 第 14 WGSL シェーダー `RAW_DEBAYER_V160_WGSL`・AI インペインティング＆ロトマット 2.0・Deep Compositing・6DoF SLAM AR オクルージョン・Camera RAW 非破壊現像（`v160_render`）**、v15.0 GPU Surface Present/並列フィルムストリップ/3DGS・NeRF、v14.0〜v0.1 全レンダラ（全 14 本 WGSL Naga 検証済）＆ゴールデン視覚回帰テスト |
| `crates/ai` (`ve-ai`) | 自動文字起こし 3 モード（ローカル Whisper/VAD・Gemini・Claude）、Claude 字幕文脈補正、OS 資格情報ストア、課金確認ガード、TTS ファイルペア取込＆ローカル API |
| `crates/mcp` (`ve-mcp`) | 内蔵 MCP サーバー（ローカル Streamable HTTP `127.0.0.1` + 起動時ベアラートークン認証、**ドメイン別 16 サブモジュール分割構成 `crates/mcp/src/tools/`**、v16.0 新規 4 ツール含む **全 128 ツール**） |
| `crates/app` (`ve-app`) | `eframe`（`wgpu`）+ `egui_dock` デスクトップアプリ（3 空間 UI・6 スタジオ Hub 統合ウィンドウ＆`Ctrl+K` コマンドパレット・**v16.0 インペインティング＆ロト 2.0 / Deep 合成 / 6DoF SLAM / Camera RAW デベイヤパネル**・v15.0〜v0.1 全機能統合） |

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
