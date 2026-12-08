# Next-Gen Hybrid Video Editor (`video-editing-app_AG`)

After Effects の**高度な表現力・アニメーション制御**、AviUtl2 の**軽快なタイムライン編集（NLE）**、そして **AI ネイティブな操作基盤（内蔵 MCP）** を単一環境で融合する Pure Rust（ゼロ `unsafe`）動画編集ソフトです。

* **仕様書 (v1.1):** [docs/spec.md](docs/spec.md)
* **アーキテクチャ設計書:** [docs/architecture.md](docs/architecture.md)
* **プラグイン＆カスタム WGSL 開発ガイド:** [docs/plugin-guide.md](docs/plugin-guide.md)
* **ロードマップ:** [docs/future_features.md](docs/future_features.md)
* **コントリビューションガイド:** [CONTRIBUTING.md](CONTRIBUTING.md)
* **変更履歴:** [CHANGELOG.md](CHANGELOG.md)

---

## 主な特徴（v20.0.0 Neural Relighting, 4DGS Volumetric Editing & Spatial Audio 2.0 — 100/108 項目実装済・全 144 MCP ツール）

* **固有画像分解再ライティング・4DGS ボリューメトリック彫刻/再生・物理音響レイトレーシング IR＆ドップラー・一括 QA オートパイロット（v20.0 新搭載）:** 単一フレームを Albedo/Shading/Specular へ決定論分解し **第 18 本目の組み込み WGSL シェーダー `INTRINSIC_RELIGHT_V200_WGSL`** と仮想 3 点照明（Rembrandt/Cyberpunk/GoldenHour/Noir）で後から再照明する **AI ポートレート再ライティング（#97）**、3DGS/4DGS 点群への非破壊彫刻ブラシ＆SH 色補正＆時間変形再生を行う **4DGS ボリューメトリック彫刻エンジン（#98）**、3D 鏡像法による両耳 ITD/ILD ステレオ IR（Sabine RT60）と物理ドップラー変調畳み込みを行う **物理音響レイトレーシング室内残響（#99）**、および ITU-R BT.1702 光過敏フラッシュ・黒味・True Peak・EBU R37 リップシンクを一括監査＆1-Undo 自動修正する **マルチシーン QA オートパイロット（#100・全 144 MCP ツール / 20 ドメイン）** をすべて Pure Rust・ゼロ `unsafe`・追加外部依存ゼロで完結。
* **Optical Flow 2.0・ICVFX LED ウォール・プロシージャル Foley 48kHz・ゼロ知識 C2PA 風来歴証明（v19.0）:** マルチスケール双方向 Horn-Schunck 密フロー＆第 17 WGSL（#93）、ICVFX LED ウォール視差錐台＆モアレ低減＆Genlock 位相診断（#94）、48kHz 物理モデリング Foley 合成（#95）、ソルト付き SHA-256 マークル木選択的開示来歴証明（#96）。
* **自律マルチカム監督 AI・プロシージャル 3D 世界/気象/群衆・SMPTE DCP/IMF マスタリング・耐量子 50 年アーカイブ（v18.0）:** 感情曲線ペーシング＆ピーク B-Roll 挿入（#89）、日英プロンプト対応 fBm 地形・気象・Boids 群衆（#90）、第 16 WGSL（CIE XYZ D65 12-bit）＆SMPTE CPL/PKL/ASSETMAP XML（#91）、耐量子 WOTS+ (SHA-256) 署名＆GF(2^8) Reed-Solomon 自己修復パリティ 50 年アーカイブ（#92）。
* **NDI / SMPTE ST 2110 LAN 低遅延バス・ライブ多言語字幕翻訳＆焼込・P2P E2EE 同期＆音声通話・Euphonix/Tangent カラーパネル（v17.0）:** PTP IEEE 1588-2008・CRC-32・SDP ＆ 第 15 WGSL（#85）、オフライン用語集ライブ多言語翻訳＆WebVTT（#86）、ChaCha20+HMAC-SHA256 E2EE 差分チャンク＆μ-law LAN 通話（#87）、Tangent XML＆EuCon LED カラーパネルマッピング（#88）。
* **ローカル AI インペインティング＆ロトマット 2.0・Deep Compositing・6DoF SLAM＆AR オクルージョン・Camera RAW / CinemaDNG デベイヤ（v16.0）:** 完全オフラインの動画オブジェクト除去インペインティング＆ロトマット 2.0（#81）、Beer-Lambert 厳密体積分割＆`.vedeep` 入出力の Deep Compositing（#82）、6DoF SLAM カメラ追跡＆AR 深度オクルージョン（#83）、5×5 Malvar-He-Cutler デベイヤ（第 14 WGSL）＆CinemaDNG 入出力（#84）。
* **GPU プレビュー直結スワップチェーン・並列フィルムストリップ/4 段階波形ピラミッド・3DGS/NeRF・Dolby Atmos ADM BWF（v15.0）:** Direct Zero-Copy Surface Present（全 18 本組み込み WGSL Naga 一括検証）、`std::thread::scope` 並列フィルムストリップ＆4 段階波形ピラミッド、3DGS `.ply` EWA 楕円体ガウス α ソート＆簡易 NeRF レイマーチ、Dolby Atmos 互換 ADM BWF (`bext`/`axml`/`chna`) 7.1.4/5.1.2 ＆ バイノーラル HRTF モニタ。
* **Tri-Workspace UX（3 空間）× 6 スタジオ Hub 統合 ＆ `Ctrl+K` ファジー検索コマンドパレット:** 「メイン編集空間」「モーション合成空間」「ノード合成空間」の **3 空間を維持** しつつ、v0.9〜v20.0 **100/108 ロードマップ機能** を制作ロール別の **6 スタジオ Hub（`Edit` / `VFX & Motion` / `Color` / `Audio` / `AI & Collab` / `Deliver`）** へ機能ゼロ欠落で完全統合。**`Ctrl+K` ファジー検索コマンドパレット**（日英・`#1`〜`#100`・MRU 優先）から全ツールへ 1 秒で到達できます。
* **内蔵 MCP ドメイン別モジュール分割（全 144 MCP ツール / 20 ドメイン・完全オフライン AI 連携）:** 内蔵 MCP サーバー（ローカル Streamable HTTP + ベアラートークン認証）をドメイン別 **20 サブモジュール群** へ体系化し、v20.0 新規 4 ツールを含む **全 144 MCP ツール** を提供。GUI・ハードウェア・AI の全操作が `CommandBus` を経由し、`Ctrl+Z` Undo/Redo・`history.jsonl` クラッシュ復旧・承認ゲート・SSIM 視覚自己検査を保証。

---

## ワークスペース構成

| クレート | 役割 |
| :--- | :--- |
| `crates/core` (`ve-core`) | 有理数タイムベース、**v20.0 固有画像分解再ライティング・4DGS 彫刻/再生・物理音響レイトレーシング IR＆ドップラー・一括 QA オートパイロット（`v200_neural_relight_4dgs`）**、v19.0〜v0.1 全コア機能、`CommandBus`（`Arc<Project>` 50% 省メモリ Undo/Redo・クラッシュ復旧） |
| `crates/media` (`ve-media`) | FFmpeg / FFprobe 外部 CLI ラッパー（RTMP/RTMPS/SRT＋MKV ISO tee・SMPTE TC 抽出・HW デコード・常駐 `VideoStreamDecoder`・可変プロキシ・HDR10 PQ 10-bit HEVC・NVENC/QSV/AMF）、`symphonia` 音声デコード |
| `crates/audio` (`ve-audio`) | プレビュー／書き出し共通 `AudioGraph`、v15.0 Dolby Atmos 互換 ADM BWF 7.1.4/5.1.2/5.1 VBAP＋最大 16 移動 3D オブジェクト＆バイノーラル HRTF モニタ（`atmos_mixer`）、v12.0 統合プロ DAW（FFT/8-Band EQ/Phase Vocoder/STEM+AAF）、オーディオ修復・ADR・5.1ch/FOA Ambisonics、ポッドキャスト、自動 BGM、Foley/SFX、AI 吹替、DSP 18 種、WASAPI 出力 |
| `crates/plugin-api` (`ve-plugin-api`) | OSS 公開プラグイン API ＋ Pure-Rust ゼロ `unsafe` WebAssembly 1.0 サンドボックス VM ＆ v14.0 プラグインエコシステム v2（音声 DSP / トランジション / ジェネレータ / 宣言的 UI / SemVer / SHA-256 パッケージ管理 `ecosystem_v2`） |
| `crates/render` (`ve-render`) | Linear sRGB（`Rgba16Float`）+ Premultiplied Alpha 合成、**v20.0 第 18 WGSL シェーダー `INTRINSIC_RELIGHT_V200_WGSL`・固有画像分解再ライティング / 4DGS / 物理音響 HUD / QA オートパイロット HUD（`v200_render`）**、v19.0〜v0.1 全レンダラ（全 18 本 WGSL Naga 検証済）＆ゴールデン視覚回帰テスト |
| `crates/ai` (`ve-ai`) | 自動文字起こし 3 モード（ローカル Whisper/VAD・Gemini・Claude）、Claude 字幕文脈補正、OS 資格情報ストア、課金確認ガード、TTS ファイルペア取込＆ローカル API |
| `crates/mcp` (`ve-mcp`) | 内蔵 MCP サーバー（ローカル Streamable HTTP `127.0.0.1` + 起動時ベアラートークン認証、**ドメイン別 20 サブモジュール分割構成 `crates/mcp/src/tools/`**、v20.0 新規 4 ツール含む **全 144 ツール**） |
| `crates/app` (`ve-app`) | `eframe`（`wgpu`）+ `egui_dock` デスクトップアプリ（3 空間 UI・6 スタジオ Hub 統合ウィンドウ＆`Ctrl+K` コマンドパレット・**v20.0 固有画像再ライティング / 4DGS 彫刻 / 物理音響 IR / QA オートパイロットパネル**・v19.0〜v0.1 全機能統合） |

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
