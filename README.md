# Next-Gen Hybrid Video Editor (`video-editing-app_AG`)

After Effects の**高度な表現力・アニメーション制御**、AviUtl2 の**軽快なタイムライン編集（NLE）**、そして **AI ネイティブな操作基盤（内蔵 MCP）** を単一環境で融合する Pure Rust（ゼロ `unsafe`）動画編集ソフトです。

* **仕様書 (v1.1):** [docs/spec.md](docs/spec.md)
* **アーキテクチャ設計書:** [docs/architecture.md](docs/architecture.md)
* **プラグイン＆カスタム WGSL 開発ガイド:** [docs/plugin-guide.md](docs/plugin-guide.md)
* **ロードマップ:** [docs/future_features.md](docs/future_features.md)
* **コントリビューションガイド:** [CONTRIBUTING.md](CONTRIBUTING.md)
* **変更履歴:** [CHANGELOG.md](CHANGELOG.md)

---

## 主な特徴（v21.0.0 Collaborative Live Production Cloud-Free OS & Hardware Ecosystem 2.0 — 104/108 項目実装済・全 148 MCP ツール）

* **分散型 LAN GPU レンダーファブリック・リアルタイム AR ライブスタジオ・双方向 DMX512/OSC/MIDI/LTC 同期・Pro QC スコープ群（v21.0 新搭載）:** LAN 内複数 GPU ノードのハートビート＆性能スコアで 4K/8K フレームをタイル分割・離脱耐障害再割当＆SHA-256 結合検証する **分散型 LAN GPU レンダーファブリック（#101）**、クロマキー不要の決定論前景分離・スピル抑制・仮想カメラ連動 3D セット合成＆仮想モニター埋め込みを行う **リアルタイム AR ライブスタジオ（#102・第 19 本目の組み込み WGSL シェーダー `AR_LIVE_STUDIO_V210_WGSL`）**、タイムラインビート・色連動の Art-Net 530B DMX512 パケット・OSC・MIDI CC および 48kHz SMPTE 12M LTC バイフェーズ音声波形を生成する **双方向舞台照明＆タイムコード同期（#103）**、および Rec.709/DCI-P3/Rec.2020 ガモット境界付き CIE 1931 xy 色度図・3D LUT 格子変形・L/R 位相相関・4x オーバーサンプリング True Peak (dBTP) を計測する **プロフェッショナル QC スコープ群（#104・全 148 MCP ツール / 21 ドメイン）** をすべて Pure Rust・ゼロ `unsafe`・追加外部依存ゼロで完結。
* **固有画像分解再ライティング・4DGS ボリューメトリック彫刻/再生・物理音響レイトレーシング IR＆ドップラー・一括 QA オートパイロット（v20.0）:** 第 18 本目 WGSL `INTRINSIC_RELIGHT_V200_WGSL`＆仮想 3 点再照明（#97）、4DGS 非破壊彫刻＆SH 色補正（#98）、3D 鏡像法両耳 IR＆物理ドップラー（#99）、ITU-R BT.1702 光過敏/黒味/True Peak/リップシンク一括監査＆1-Undo 自動修正（#100）。
* **Optical Flow 2.0・ICVFX LED ウォール・プロシージャル Foley 48kHz・ゼロ知識 C2PA 風来歴証明（v19.0）:** マルチスケール双方向 Horn-Schunck 密フロー＆第 17 WGSL（#93）、ICVFX LED ウォール視差錐台＆モアレ低減＆Genlock 位相診断（#94）、48kHz 物理モデリング Foley 合成（#95）、ソルト付き SHA-256 マークル木選択的開示来歴証明（#96）。
* **自律マルチカム監督 AI・プロシージャル 3D 世界/気象/群衆・SMPTE DCP/IMF マスタリング・耐量子 50 年アーカイブ（v18.0）:** 感情曲線ペーシング＆ピーク B-Roll 挿入（#89）、日英プロンプト対応 fBm 地形・気象・Boids 群衆（#90）、第 16 WGSL（CIE XYZ D65 12-bit）＆SMPTE CPL/PKL/ASSETMAP XML（#91）、耐量子 WOTS+ (SHA-256) 署名＆GF(2^8) Reed-Solomon 自己修復パリティ 50 年アーカイブ（#92）。
* **NDI / SMPTE ST 2110 LAN 低遅延バス・ライブ多言語字幕翻訳＆焼込・P2P E2EE 同期＆音声通話・Euphonix/Tangent カラーパネル（v17.0）:** PTP IEEE 1588-2008・CRC-32・SDP ＆ 第 15 WGSL（#85）、オフライン用語集ライブ多言語翻訳＆WebVTT（#86）、ChaCha20+HMAC-SHA256 E2EE 差分チャンク＆μ-law LAN 通話（#87）、Tangent XML＆EuCon LED カラーパネルマッピング（#88）。
* **ローカル AI インペインティング＆ロトマット 2.0・Deep Compositing・6DoF SLAM＆AR オクルージョン・Camera RAW / CinemaDNG デベイヤ（v16.0）:** 完全オフラインの動画オブジェクト除去インペインティング＆ロトマット 2.0（#81）、Beer-Lambert 厳密体積分割＆`.vedeep` 入出力の Deep Compositing（#82）、6DoF SLAM カメラ追跡＆AR 深度オクルージョン（#83）、5×5 Malvar-He-Cutler デベイヤ（第 14 WGSL）＆CinemaDNG 入出力（#84）。
* **GPU プレビュー直結スワップチェーン・並列フィルムストリップ/4 段階波形ピラミッド・3DGS/NeRF・Dolby Atmos ADM BWF（v15.0）:** Direct Zero-Copy Surface Present（全 19 本組み込み WGSL Naga 一括検証）、`std::thread::scope` 並列フィルムストリップ＆4 段階波形ピラミッド、3DGS `.ply` EWA 楕円体ガウス α ソート＆簡易 NeRF レイマーチ、Dolby Atmos 互換 ADM BWF (`bext`/`axml`/`chna`) 7.1.4/5.1.2 ＆ バイノーラル HRTF モニタ。
* **Tri-Workspace UX（3 空間）× 6 スタジオ Hub 統合 ＆ `Ctrl+K` ファジー検索コマンドパレット:** 「メイン編集空間」「モーション合成空間」「ノード合成空間」の **3 空間を維持** しつつ、v0.9〜v21.0 **104/108 ロードマップ機能** を制作ロール別の **6 スタジオ Hub（`Edit` / `VFX & Motion` / `Color` / `Audio` / `AI & Collab` / `Deliver`）** へ機能ゼロ欠落で完全統合。**`Ctrl+K` ファジー検索コマンドパレット**（日英・`#1`〜`#104`・MRU 優先）から全ツールへ 1 秒で到達できます。
* **内蔵 MCP ドメイン別モジュール分割（全 148 MCP ツール / 21 ドメイン・完全オフライン AI 連携）:** 内蔵 MCP サーバー（ローカル Streamable HTTP + ベアラートークン認証）をドメイン別 **21 サブモジュール群** へ体系化し、v21.0 新規 4 ツールを含む **全 148 MCP ツール** を提供。GUI・ハードウェア・AI の全操作が `CommandBus` を経由し、`Ctrl+Z` Undo/Redo・`history.jsonl` クラッシュ復旧・承認ゲート・SSIM 視覚自己検査を保証。

---

## ワークスペース構成

| クレート | 役割 |
| :--- | :--- |
| `crates/core` (`ve-core`) | 有理数タイムベース、**v21.0 分散 LAN GPU レンダーファブリック・AR ライブスタジオ・DMX512/OSC/MIDI/LTC 同期・Pro QC スコープ群（`v210_live_fabric_qc`）**、v20.0〜v0.1 全コア機能、`CommandBus`（`Arc<Project>` 50% 省メモリ Undo/Redo・クラッシュ復旧） |
| `crates/media` (`ve-media`) | FFmpeg / FFprobe 外部 CLI ラッパー（RTMP/RTMPS/SRT＋MKV ISO tee・SMPTE TC 抽出・HW デコード・常駐 `VideoStreamDecoder`・可変プロキシ・HDR10 PQ 10-bit HEVC・NVENC/QSV/AMF）、`symphonia` 音声デコード |
| `crates/audio` (`ve-audio`) | プレビュー／書き出し共通 `AudioGraph`、v15.0 Dolby Atmos 互換 ADM BWF 7.1.4/5.1.2/5.1 VBAP＋最大 16 移動 3D オブジェクト＆バイノーラル HRTF モニタ（`atmos_mixer`）、v12.0 統合プロ DAW（FFT/8-Band EQ/Phase Vocoder/STEM+AAF）、オーディオ修復・ADR・5.1ch/FOA Ambisonics、ポッドキャスト、自動 BGM、Foley/SFX、AI 吹替、DSP 18 種、WASAPI 出力 |
| `crates/plugin-api` (`ve-plugin-api`) | OSS 公開プラグイン API ＋ Pure-Rust ゼロ `unsafe` WebAssembly 1.0 サンドボックス VM ＆ v14.0 プラグインエコシステム v2（音声 DSP / トランジション / ジェネレータ / 宣言的 UI / SemVer / SHA-256 パッケージ管理 `ecosystem_v2`） |
| `crates/render` (`ve-render`) | Linear sRGB（`Rgba16Float`）+ Premultiplied Alpha 合成、**v21.0 第 19 WGSL シェーダー `AR_LIVE_STUDIO_V210_WGSL`・AR ライブスタジオ / LAN ファブリック HUD / DMX・LTC HUD / Pro QC スコープ HUD（`v210_render`）**、v20.0〜v0.1 全レンダラ（全 19 本 WGSL Naga 検証済）＆ゴールデン視覚回帰テスト |
| `crates/ai` (`ve-ai`) | 自動文字起こし 3 モード（ローカル Whisper/VAD・Gemini・Claude）、Claude 字幕文脈補正、OS 資格情報ストア、課金確認ガード、TTS ファイルペア取込＆ローカル API |
| `crates/mcp` (`ve-mcp`) | 内蔵 MCP サーバー（ローカル Streamable HTTP `127.0.0.1` + 起動時ベアラートークン認証、**ドメイン別 21 サブモジュール分割構成 `crates/mcp/src/tools/`**、v21.0 新規 4 ツール含む **全 148 ツール**） |
| `crates/app` (`ve-app`) | `eframe`（`wgpu`）+ `egui_dock` デスクトップアプリ（3 空間 UI・6 スタジオ Hub 統合ウィンドウ＆`Ctrl+K` コマンドパレット・**v21.0 LAN レンダーファブリック / AR ライブスタジオ / DMX512・LTC / Pro QC スコープパネル**・v20.0〜v0.1 全機能統合） |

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
