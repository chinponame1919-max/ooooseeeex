# RUST CITY — GTA風オープンワールド (Rust + wgpu + WGSL)

**Rust + wgpu + WGSL だけ**で書かれたGTA風のオープンワールドゲームです。
Android APK (arm64 / NativeActivity) とデスクトップ (winit) の両方で動作します。
レンダリングはすべて自前のWGSLシェーダー(3Dパス / スカイパス / UIパス)で行い、
UIはegui等を使わず自作の5x7ビットマップフォント + 四角形/円/リング/星/三角プリミティブで描画する
**デスクトップ風HUD**(モバイルUIなし)です。依存は `wgpu` / `winit` / `pollster` のみ。

## ゲーム内容

- **プロシージャル生成の都市**: 12x12ブロック、高層ビル群、公園、歩道、車線、公会堂風ランドマークなしの純然たる街並み。昼→夕→夜のリアルタイムの時間経過(建物の窓が夜に点灯、星空が出現)
- **カーアクション**: アーケード走行、ハンドブレーキ、衝突ダメージ、追尾カメラ(マウスオービット)
- **徒歩モード / カージャック**: F キーで降りる・乗る。走行中の車を奪うと手配星が増える
- **交通**: 車線を走るNPC車(前方車を検知して減速)、避ける歩行者
- **警察システム**: 手配レベルに応じてパトカーが出現・追跡。連絡時にBUMPダメージ、徒歩で包囲されると BUSTED。一定時間逃走すると手配解除
- **ピックアップ**: 黄色いマーカーを回収して $150 獲得(DELIVERY COMPLETE 表示)
- **WASTED / BUSTED**: 死亡・逮捕でリスポーンと罰金
- **GTA風HUD**: 右上に所持金・手配星・体力バー、左下に回転する円形ミニマップ(道路/公園/警察/ピックアップ/自機の矢印)、右下に速度計(針+KM/H)、中央にメッセージ、ゾーン名バナー(DOWNTOWN / OLD DOCKS / NORTH MARKS / SUNSET FIELDS / EAST GROVE)、時計

## 操作 (デスクトップUI・マウス+キーボード)

| キー | 動作 |
|---|---|
| W / A / S / D | 走行・運転 / 移動 |
| マウス移動 | カメラ視点(運転中は自動復帰) |
| F または E | 車に乗る / 降りる(カージャック) |
| Space | ハンドブレーキ |
| Shift | ダッシュ(徒歩) |
| Esc | ポーズメニュー |

Androidでは(要望どおりモバイルUIは表示しません)タップ=乗降、ドラッグ=視点、2本指=アクセルという最小入力のみをネイティブに処理します。

## ビルド

### デスクトップ

```bash
cargo run -p gtawgucity-desktop --release
```

### Android APK (arm64)

JDK 17 + Android SDK (platform 34 / build-tools 34) + NDK r27 + `cargo-apk` が必要。

```bash
export JAVA_HOME=...            # JDK 17
export ANDROID_HOME=...         # Android SDK
export ANDROID_NDK_ROOT=...     # NDK
cd game
cargo apk build --release
# → target/release/apk/gtawgucity.apk
adb install target/release/apk/gtawgucity.apk
```

署名は `game/release.keystore` (デバッグ用自己署名) で行われます。

## three.js → ネイティブ移植について

「three.jsでモデリングしてネイティブへ移植」するパイプラインの考え方:

1. **本プロジェクトのアプローチ**: three.jsが内部でやっていること(ジオメトリ生成・行列計算・フラットシェーディング)をRustに直接移植しています。
   - `game/src/mesh.rs` — `THREE.BoxGeometry` 相当のBoxメッシュ生成(24頂点/36インデックス、法線・頂点カラー付き)
   - `game/src/math.rs` — `THREE.Matrix4` / `Vector3` 相当の最小行列ライブラリ(列優先、WebGPU深度レンジ[0,1]の透视変換)
   - `game/src/city.rs` — シティブロックのプロシージャル生成
   - インスタンシング (`wgpu::VertexStepMode::Instance`) で車・人・ピックアップを1ドローコールで描画
2. **three.js製モデルを持ち込む場合**: three.js の `GLTFExporter` で `.glb` にエクスポートし、Rust側でglTFローダ(`tobj`/`gltf` クレート)を追加して `Mesh` 構造体に読み込めば、既存のシェーダー・パイプラインはそのまま使えます(頂点レイアウト pos/normal/color 互換)。

## 構成

```
Cargo.toml            # ワークスペース (game + desktop)
game/                 # ゲーム本体 (cdylib + rlib) ← これがAPKになる
  src/
    lib.rs            # エントリ (android_main / run_desktop) + WGSL検証テスト
    math.rs           # Vec2/3/4, Mat4 (列優先), 透视/look_at, xorshift RNG
    font.rs           # 自作5x7ビットマップフォント (A-Z, 0-9, 記号)
    mesh.rs           # Box/Quadメッシュ生成, 車/人/ピックアップ/木のモデル
    city.rs           # 都市生成 (ブロック/道路/ビル/公園/車線), 円vsAABB衝突
    entities.rs       # 車・歩行者・ピックアップの状態とインスタンス化
    game.rs           # ワールド更新 (プレイヤー/警察/手配/ミニマップ用状態)
    ui.rs             # GTA風HUD構築 (ミニマップ/速度計/手配星/所持金...)
    render.rs         # wgpuパイプライン (3D/スカイ/UI), インスタンシング
    shaders/scene.wgsl  # ライティング + 夜間窓ライト + フォグ
    shaders/sky.wgsl    # 空グラデーション + 太陽 + 星
    shaders/ui.wgsl     # 矩形/円/リング/星/三角 + 円形クリップ(ミニマップ)
desktop/              # デスクトップ用薄いランナー (cargo run)
```

## テスト

```bash
cargo test -p gtawgucity --lib
```
数学(透视変換のnear/far)、衝突解決、都市生成の決定性、車 physics、
車線走行、WGSLのパース/バリデーション(naga)など 29 テスト。
