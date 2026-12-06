# Changelog

## [Unreleased]

## [0.1.0] - 2026-12-05

### Changed

- Upgrade WML2 to 0.1.0 and `icc-profile` to 0.1.1, opting into `retro` to keep legacy retro format support and migrating EXIF/extension helpers to `wml2::metadata::exif` and `get_decoder_extensions` / `get_encoder_extensions`.
- Synchronize the five Rust package versions and desktop, Android and iOS application metadata at 0.1.0 (mobile build number 31).

### Fixed

- Sync `current_path` on image load failure and wrap long alert dialog text (#32, #39).
- Resolve `float_literal_f32_fallback` future-incompatibility warnings and `AtomicU64::fetch_update` deprecation warnings (#45).

## [0.0.30] - 2026-11-14

### Changed

- Update desktop and shared core to WML2 0.0.47 and icc-profile 0.1.0, retaining the existing pixel decode, orientation, animation and cancellation paths.
- Synchronize the five Rust package versions and desktop, Android and iOS application metadata at 0.0.30 (mobile build number 30).

### Added

- Retain successful decode metadata and individual warnings through the desktop image, resize and preload/cache pipeline.
- Show source ICC metadata, decoded output color space and actual color-processing outcomes separately in Image Information. Missing, malformed and unmapped outcomes remain unknown; profile presence and warning text never imply a successful color conversion.
- Preserve per-output TIFF/PSD/JPEG XL status mapping and keep external plugin color processing unknown when no result is available. See [color diagnostics](docs/color-diagnostics.md).

### Fixed

- Read EXIF information from the exact successful decode rather than re-decoding the current path.
- Keep long Image Information content scrollable with the title and Close button reachable.

### Tests

- Cover CMYK managed/missing/invalid-profile outcomes, decoder warnings, TIFF output isolation, JPEG XL animation, cache/resize retention and malformed/future metadata.
- Verify the diagnostics in the actual Linux Viewer UI, including navigation, reload and scrolling. Application distribution is not part of this version preparation.

## [0.0.29] - 2026-11-11

### Changed

- Upgrade desktop and shared core to WML2 0.0.45 and align all reader dependencies on bin-rs 0.1.0, including webp-rust 0.5.0, avif-rust 0.3.0 and icc-profile 0.0.8.
- Preserve the existing sRGB RGBA8 display, animation, orientation and cooperative cancellation contracts. Desktop release builds keep AVIF opt-in.

### Tests

- Revalidate the existing workspace tests and copied sample decodes with the aligned reader/codec dependency graph. See [validation and limitations](docs/wml2-045-validation.md).

## [0.0.28] - 2026-11-11

### Changed

- Upgrade the desktop and shared core dependency to published WML2 0.0.44, aligning the shared core reader with bin-rs 0.0.11.
- Decode the supported bounded RGB/XYB and SDR Gray JPEG XL animation subset through the existing sRGB RGBA8 display path. HDR, general Gray ICC profiles and unsupported animation features remain outside this contract.
- Forward the shared core cancellation probe into the JPEG XL decoder and retain its typed cancellation result instead of reporting a decode failure.
- Remove the iOS-specific CI job while retaining desktop, cross-target and Android checks.

### Tests

- Compare synthetic XYB/ICC16 and GrayAlpha8 animation frames with independent libjxl pixel references, including timing, loops, bounds, cancellation and a fresh decode after cancellation.

## [0.0.27] - 2026-10-30

### Added

- Decode JPEG XL still images with WML2 0.0.40, applying the reconstructed ICC profile to sRGB display pixels.

### Fixed

- Avoid applying EXIF orientation twice when the decoder has already oriented the image.
- Treat `.mki` as the MAKI format when resolving per-format plugin preferences.

### Changed

- Update `Swatinem/rust-cache` to 2.9.3.

## [0.0.26] - 2026-10-24

### Added

- Add per-image-format preferred decoder settings for 17 desktop formats, with compatible `config.toml` persistence and automatic fallback when a provider is unavailable or fails.

### Changed

- Reuse the encoded bytes already read for a preferred-decoder probe when falling back to the built-in decoder, avoiding a second file or network read.

## [0.0.25] - 2026-10-23

### Changed

- Upgrade the desktop and shared core dependency to published WML2 0.0.39.

### Fixed

- Read JPEG images whose optional EXIF metadata previously stopped the built-in decoder; retain valid Orientation 1-8 and resource/error boundaries from WML2.
- Preserve the original built-in decode or file error when no plugin succeeds, instead of replacing it with a generic plugin error.

## [0.0.24] - 2026-10-18

### Changed

- ディレクトリ列挙で取得した種類・更新日時・サイズをナビゲーションでも再利用し、SMB上の大量ファイルへの個別問い合わせを削減
- `actions/download-artifact` 8.0.2、`actions/upload-artifact` 7.0.2、`actions/setup-java` 6.1.0へ更新

### Fixed

- 内蔵デコーダのEXIF Orientation（1〜8）を表示・サムネイルへ反映し、回転後の縦横サイズとアニメーションの全フレームを統一
- 画像表示後も初期走査が続く間の待機表示と、先読み・見開き相方のためのUIスレッド側再走査を解消

## [0.0.23] - 2026-10-10

### Changed

- 内蔵していたWML2のソースを削除し、crates.ioの`wml2 = "=0.0.33"`へ切り替え（PR #19）
- WML2 0.0.33のコールバック型デコードAPIへ移行し、デコード中のキャンセルと制限エラー変換を維持
- PCD/VSPを含むデコーダを最新WML2実装へ更新

### Fixed

- 差分フレームが小さいアニメーションでも、合成後に保持する全画面フレームのRGBA総量を制限へ算入し、過大なメモリ確保を防止

## [0.0.22] - 2026-10-04

### Changed

- デスクトップのメニュー・設定・ファイラーを更新し、画像切り替え効果を改善
- 大量フォルダの一覧描画を可視範囲に限定し、再帰閲覧では並べ替え済み一覧を再利用
- CIのGradle setup actionを6.4.0へ更新（PR #17）

### Fixed

- ファイラー選択・表示画像・ナビゲーションの同期、サムネイルクリック中のパニック、削除・移動後のページ送り
- ZIP/LHAの初期表示・降順Home/Endと、`.wmltxt`の書庫参照・編集後の現在位置
- グレースケール変更時の先読み無効化、CPU拡縮の先読み倍率と見開き相方ページの倍率不整合
- サブファイラーの再表示、システムテーマへの追従、フォルダ境界を含む再帰見開き送り
- キャッシュへ戻ったアニメーションの先頭フレーム表示（PR #18）

## [0.0.19] - 2026-08-11

### Changed

- Androidを`NativeActivity + eframe`から`ComponentActivity + Jetpack Compose`のモバイル専用UIへ全面置換
- Rust処理をplatform非依存`wml2viewer-core`とhandle管理専用`wml2viewer-android` JNI bridgeへ分離
- Android設定をデスクトップ`config.toml`から分離し、versioned Proto DataStore `MobileConfigV1`へ移行
- 位置ベースの3×3タッチ、スマホ/タブレット別レイアウト、横向き漫画の表紙単独+見開き、日英resourceを追加
- SAFを選択ツリーの直接参照へ変更し、旧全ツリーsnapshotとmarker pollingを廃止

### Added

- `EntryRef`/`SourceCapabilities` provider契約とSAF/SMB2/3 provider
- Room `TransferJobV1` journal、Foreground WorkManager転送、衝突処理、provider跨ぎSHA-256検証
- Android Keystore AES-256-GCMによるSMB資格情報保護とtemporary LRU cache
- 内蔵/Android OS codec router、形式別優先設定、実行時capability probe
- GIF/APNG/WebP向けのframe数・loop・duration・独立所有frame handleを持つJNI animation ABI
- ZIP/LHA/`.wmltxt` entryの内部decodeと、OS codecへ渡すsize limit付きowned encoded-byte handle
- direct RGBA bufferからPNG/JPEG/WebPを生成するrequest-aware JNI encoderと専用encode error code
- metadata先行検査、fallible allocation、`limit + 1`読込によるdirect encoded/archive/entry各64MiB上限と、poster 4096×4096・animation 4096 frames・RGBA総量128MiBのJNI公開前検査。Kotlin側は128MiB byte-weighted Bitmap LRUとtile変換を使い、必要frameのみをcopy/releaseするbounded streaming再生
- `wml2viewer-core`の見開き・前後anchor・先読みをAndroidへ公開するstateless `planReading` JNIと、wire v1を検証してABI整数を隠すtyped Kotlin planner
- source/profile復元後にopaque entry identityとlogical archive pageを再構成するモバイル専用last-location保存
- 新規SAF grantの登録失敗時rollbackと、一時system-tree exportで原本保護のため`REPLACE`を無効化するcollision policy
- 将来のSwiftUI/Files/ImageIO接続を定義するiOS/iPadOS platform contract
- Android API 29/36向けのunit/Compose/instrumentation/SMB/security検証基盤
- `am force-stop`を挟む二段階last-location復元、実Keystore alias失効、StrictMode/ANR/secret scanのCI gate

### Removed

- Android向け`android_main`、Android eframe backend、旧SAF snapshot、marker file監視、デスクトップUI/設定のAndroid流用

## [0.0.16] - 2026-05-17:
### Changed
- UIの調整

## [0.0.15] - 2026-04-25

### Added
- キーバインド設定 UI（設定画面でのキーマッピング一覧表示・編集）
- デフォルトキーバインドをパブリック関数として公開
- キーバインドのテキストキー定義を追加
- EXIF メタデータ表示のサポート
- ズームアクションの追加（新しいズーム操作）
- `PreviousImageAction` の実装
- リソーステキストのオーバーライド機能の改善（デフォルト設定ディレクトリを考慮したサジェストパスを追加）
- ヘルプドキュメントの更新（キーバインド一覧表示の改善）
- ファイルアクション機能の強化と UI 統合
- `next_policy_directory` が zip および listed 仮想ルートを直接返すように修正
- ビューワーリクエスト ID 割り当てとプリロード管理の実装（`ViewerApp`）
- ビューワー機能・リソース管理のユニットテスト追加
- ファイルシステム操作・ソート・UI インタラクションの包括的テスト追加
- ビューワーモジュールを `dialogs.rs` / `navigation.rs` / `workers.rs` に分割リファクタリング
- `filesystem/function.rs` として独立したファイルシステム関数モジュールを追加

- [x] test filesystem::tests::listed_file_returns_to_directory_on_next_and_prev の不具合修正(テスト側を修正: フラットナビゲーションは.wmltxtを展開しない設計に合わせた)
1. [*] キーバインドのカスタマイズ 
  - [x] デフォルト・キーバインドの変更
  - [*] 設定UI（初心者向けフォーム）
    - [x] |ファンクション| **101キー以上**のキーイベントの組み合わせをフォームで設定できる
    - [x] キー入力イベントを拾ってキー欄へ自動挿入するインプットボックス
    - [x] 日本語リソースの追加
    - [x] マウスイベントのマッピング
    - [x] デフォルトマッピング一覧を設定画面に最初から表示させる（デフォルトは変更される予定）
      - [x] 表示を表形式に変更し、スクロール可能にする
      - [+] 次の画面の場合、space allow 左クリックが割り当てられているイベントをすべて表示する
      - [x] キーイベントを入力するとき、他のフィールドに移動するときのprimary touchを拾って上書きしてしまう問題
      - [x] primay touchなどのイベント名が日本語になっていないのでリソースの追加
      - [x] F1 = Help/ ALT + F4/ F5は変更できない。変更できないようにロックする
      - [x] CTRL, ALT, SHIFTにしているが、 MACではCTRL -> COMMAND、ALT -> OPTION、SHIFTとして表示を変える
  - [+] カスタマイズの実装チェック
  - [x] HELPの更新
  - [x] issue: HELPがソースに依存している問題の修正

2. [x] 追加ファンクション move, copy ,delete(trash), rename
    — [x] ファイル -> 再読み込み/移動/コピー/削除/リネーム
    - 再読み込みはF5に割り当てる`変更不可`
    - [x] 削除 はゴミ箱に移動する形で実装する。ゴミ箱に移動できない場合は完全削除する　削除前に確認ｓるダイアログを表示する
    - [x] 移動 とコピーは、移動先のパスを入力するダイアログを表示する。defaultは設定で設定可能
    - [x] 切り替え 移動とコピーの設定切り替えをワンクリックでできるようにする(function set_move_folder1, set_move_folder2, set_copy_folder1, set_copy_folder2 などを用意して、設定画面で切り替えられるようにする)
    - [x] 移動とコピーの設定は、ユーザーが簡単に理解できる形式で行う
    - [x] リネームは、リネーム後のファイル名を入力するダイアログを表示する。defaultは現在のファイル名で、拡張子は変更できないようにする

3. [x] 右クリックメニューの変更
   1. [+] 見栄えに問題あり
    ```
    ファイル -> 再読み込み/移動/コピー/削除
    画像 -> フォーマットを変更して保存
    表示 -> 拡大/縮小/倍率を指定/原寸大/漫画モードのオン・オフ
    画像の情報 -> metadataを整形して表示
    設定 -> 設定画面へ
    このプログラムについて 
    ```
4. [x] 画像の情報 -> metadataを整形して表示
    - [x] 画像の幅、高さ、ファイルサイズ、フォーマット、カラープロファイル、EXIF情報などを表示する
    - [x] 可能であれば、画像の作成日時や更新日時も表示する
    - [x] メタデータの表示は、ユーザーが簡単に理解できる形式で行う（例: テーブル形式やリスト形式）
    - [x] EXIF情報の表示は、必要に応じてカテゴリ分けして表示する（例: カメラ情報、撮影条件、位置情報など）
    - [x] issue: \\が \\\\ と表示される問題の修正
    - [x] `画像の情報` `このプログラムについて`などタイトルがAlartになっている部分をinfoに変更する

6. [x] Linuxにおけるプラグインメニューの表示
   - [x] susie64とsystemがないので表示させない
7. [x] ファイラー／サブファイラー／サムネイルの表示 なるべく固定位置に

### Changed
- wml2 ライブラリを 0.0.21 → 0.0.22 に更新
- キーソートロジックの強化、予約バインドの条件を簡略化
- マウスイベントバインドの整理
- 右クリックメニューの修正
- 設定メニューのイメージセクションテキストを明確化
- Windows リソースコンパイル時のアイコンファイル名を修正（`wml2viwer` → `wml2viewer`）
- コードの可読性・保守性向上のためのリファクタリング
- テストフォーマットおよび構造の改善

---

## [0.0.14] - 2026-04-17

### Added
- `path_classification.rs` 新規追加（パス種別判定ロジックを独立モジュール化）
- `wml2_formats.rs` 新規追加（wml2 フォーマット定義）
- `FilerUserRequest` enum による Filer のリクエスト状態管理
- Filer から兄弟コンテナ・ランダムコンテナへのブラウジングサポート
- ランダムファイル選択機能の追加
- ビューワーのナビゲーションアクション強化（Home/End キーによるエッジナビゲーション）
- `resolve_end_path` 関数の追加（エッジナビゲーションの改善）
- ビューワーソート順の設定
- Zip ファイルのウォーク処理の最適化
- 拡張子の自動収集機能
- `--bench` オプションの追加
- `benchlog.rs` によるベンチマークログ機能の追加
- `DisplayedPageState` に関連フィールドを統合したコンパニオン状態管理のリファクタリング
- プリロードキャッシュ機能の追加

### Fixed
- Zip ナビゲーションのバグ修正
- スキャンフォルダのバグ修正
- Filer がファイルを更新したときにビューワーが新しいファイルを反映しないバグを修正
- ビューワーと Filer の連携バグを修正
- Home/End キーのフォルダスキャンメッセージの問題を修正
- マンガモードの問題修正
- wml2 0.0.20 更新：インデックス付き PNG の修正

### Changed
- wml2 ライブラリを 0.0.19 → 0.0.20 に更新
- バックグラウンドファイルシステムリクエスト処理を削除（リファクタリング）
- ファイルシステムの再初期化処理の改善
- リクエスト陳腐化チェックの実装
- コードの可読性・一貫性向上のためのリファクタリング

---

## [0.0.13] - 2026-04-11

### Changed
- 0.0.12 からのリビルド（内部構造の整理）

---

## [0.0.12] - 2026-04-11

### Added
- wml2viewer の初回インポート
- 基本的な画像ビューワー機能（egui + wml2 ベース）
- ファイラー（ファイル一覧）機能
- Zip ファイルブラウジング
- 基本的なナビゲーション操作

---

[0.0.15]: https://github.com/MITH-mmk/wml2viewer/compare/wml0.0.14...HEAD
[0.0.14]: https://github.com/MITH-mmk/wml2viewer/compare/0.0.12...wml0.0.14
[0.0.13]: https://github.com/MITH-mmk/wml2viewer/releases/tag/0.0.13
[0.0.12]: https://github.com/MITH-mmk/wml2viewer/releases/tag/0.0.12
