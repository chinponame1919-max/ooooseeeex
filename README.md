# JP Town — Rust + wgpu 3Dデモ

Rust + wgpu + WGSLで書かれた、日本の田舎町を舞台にした3Dウォーキングデモです。

## シーン

- メインストリートに沿って並ぶ建物（木造・漆喰・コンクリート）
- 赤い鳥居
- 電柱
- 小さな神社
- 簡易ディレクショナルライティング

## 操作

| 入力 | 動作 |
|---|---|
| マウス移動 | 視点回転（カーソルキャプチャ） |
| W / S | 前後移動 |
| A / D | 左右移動 |
| Q / E | 上下移動 |
| F11 | フルスクリーン切り替え |
| Esc | カーソル解放（クリックで再キャプチャ） |

## ビルド

### Windows (.exe)

GitHub Actionsで自動ビルドされます。Actionsタブからアーティファクトをダウンロードしてください。

手動ビルド:
```bash
cargo build --release -p jp_town
```
実行ファイル: `target/release/jp_town.exe`

### Linux

```bash
cargo build --release -p jp_town
```
実行ファイル: `target/release/jp_town`

##依存

- `wgpu` 0.19
- `winit` 0.29
- `bytemuck`
- `pollster`
