## サーバーのエラー

error-account-not-found = アカウントが見つかりません
error-asset-gone = アセットが見つかりません
error-asset-not-found = アセット { $id } が見つかりません
error-blob-not-found = blob { $hash } が見つかりません
error-collection-not-found = コレクション { $id } が見つかりません
error-connection-not-found = 接続が見つかりません
error-derivative-not-found = { $id } の { $kind } 派生ファイルが見つかりません
error-measured-no-object = このモデルに「{ $name }」という名前のパーツはありません。含まれるもの: { $names }
error-file-in-pack-not-found = パック { $id } に { $path } が見つかりません
error-site-not-a-page = ページとして開けるのはウェブページだけです
error-site-link-expired = このページのアドレスは期限切れです。Hoard からもう一度開いてください
error-format-not-found = フォーマット { $file } が見つかりません
error-frame-sheet-aseprite-only = フレームシートがあるのは Aseprite ファイルだけです
error-frame-sheet-frames = フレームが 1 つだけか、多すぎて並べられません
error-location-not-found = 保存場所 { $id } が見つかりません
error-maintenance-task-not-found = メンテナンスタスク { $id } が見つかりません
error-open-upload-not-found = 進行中のアップロード { $id } が見つかりません
error-original-not-found = { $id } の元ファイルが見つかりません
error-pack-not-found = パック { $id } が見つかりません
error-preview-too-big = この画像は大きすぎて軽量プレビューを作れません
error-project-not-found = プロジェクト { $name } が見つかりません
error-saved-search-not-found = 保存した検索 { $id } が見つかりません
error-sign-in-first = 先にサインインしてください（またはアクセストークンを送ってください）
error-those-assets-not-found = それらのアセットが見つかりません
error-thumbnail-not-found = { $id } のサムネイルが見つかりません
error-token-not-found = トークンが見つかりません
error-upload-not-found = アップロード { $id } が見つかりません
error-pack-needs-name = パックには名前が必要です
error-no-library = ファイルを保存するライブラリの保存場所がまだありません。設定 → ライブラリの保存場所 で管理対象の保存場所を追加してください
error-upload-failed = アップロードに失敗しました: { $reason }
error-upload-no-files = アップロードにファイルがありません
error-analyze-nothing-to-do = 何もすることがありません: rules=false で、LLM はオフです
error-too-many-assets = 1 回のリクエストのアセットが多すぎます
error-change-not-found = その変更はこのアセットの履歴にありません
error-bulk-by-look = 見た目による検索は一括で編集できません。アセットを選択してください
error-too-many-items = 1 回のリクエストの項目が多すぎます
error-not-a-hash = blake3 の 16 進ハッシュではありません
error-merge-into-tag = into はタグでなければなりません
# A tag asked about isn't one: $text is what was given.
error-not-a-tag = 「{ $text }」はタグではありません
error-not-a-character = スケルトンのアニメーションを再生するのはキャラクターだけです
# Putting a tag under a broader one would go round in a circle: $parent is already under $tag (or is it).
error-tag-parent-loop = { $parent } はすでに { $tag } の下にあるため、{ $tag } をその下に入れることはできません
error-nothing-to-merge = 統合するものがありません
error-selection-size = アセット ID を 1～{ $max } 個指定してください
error-collection-needs-name = コレクションには名前が必要です
error-collection-exists = 「{ $name }」という名前のコレクションはすでにあります
error-collection-empty = コレクション { $name } は空です
error-song-not-found = 曲 { $id } が見つかりません
error-song-not-a-part = { $id } はこの曲のパートにできるサウンドではありません
error-song-two-packs = 曲のパートはすべて同じパックにある必要があります
error-song-too-few = 曲には少なくとも 2 つのサウンドが必要です
error-song-section = { $section } は曲のセクションではありません。次のいずれかを使ってください: { $sections }
error-unit-not-found = ユニット { $id } が見つかりません
error-unit-gone = そのユニットはもう存在しません
error-unit-needs-name = ユニットには名前が必要です
error-unit-exists = 「{ $name }」という名前のユニットはすでにあります
error-unit-main-taken = { $name } にはすでにメインのアセット（{ $asset }）があります。先にそのアセットに別の役割を付けてください
error-conversion-failed = { $format } に変換できませんでした: { $reason }
error-max-size = max は 64～16384 の 2 のべき乗でなければなりません
error-replace-ext = ext は短いファイル拡張子でなければなりません
error-empty-file = 空のファイルです
error-imitation-silent = 録音に背景の音から目立つものがありません。マイクに近づいてもう一度お試しください。
error-replace-duplicate = 変換したファイルはパック内の既存のファイルと重複するため、パッケージはそちらに統合されました
error-ai-address = AI のアドレスは http:// または https:// で始めてください
error-hosted-key = { $provider } の API キーを入力してください
error-hosted-address = 画像検索サービスのアドレスは http:// または https:// で始めてください
error-local-llm-action = action は list、download、delete のいずれかで、後の 2 つにはモデルが必要です
error-role = ロールは view、edit、admin のいずれかです
error-admin-only = これは管理者だけが行えます
error-view-only = このアカウントは閲覧だけができ、変更はできません。管理者が 設定 → アカウント で変更できます
error-portal-only = アカウントとトークンを管理するにはポータルにサインインしてください
error-not-from-portal = このリクエストは Hoard ポータルから送られたものではありません
error-account-name = 64 文字以内の名前を選んでください
error-password-length = { $min } 文字以上のパスワードを使ってください
error-too-many-codes = 間違ったコードが多すぎます。{ $seconds } 秒待ってください
error-already-set-up = アカウントはすでにあります。サインインしてください
error-too-many-tries = 間違った試行が多すぎます。{ $seconds } 秒待ってください
error-directory-unavailable = ディレクトリでパスワードを確認できませんでした: { $reason }
error-password-elsewhere = パスワードは、サインインに使うディレクトリまたはプロバイダーが管理しています
error-current-password = 現在のパスワードが正しくありません
error-account-source = アカウントのサインイン方法は Hoard（internal）、ディレクトリ（ldap）、OAuth のいずれかです
error-account-exists = その名前のアカウントはすでにあります
error-own-role = 自分のロールは別の管理者が変更できます
error-remove-self = サインイン中のアカウントは削除できません
error-token-name = トークンには、使うものにちなんだ名前を 80 文字以内で付けてください
error-token-role = トークンは、作成したアカウント以上のことはできません
error-wrong-setup-code = HOARD_SETUP_CODE でサーバーに指定されたセットアップコードと一致しません
error-wrong-password = 名前とパスワードが一致しません
error-folder-missing = { $path } がありません（ディスクがマウントされていない可能性があります）
error-s3-path = S3 の保存場所は s3://bucket の形式です
error-s3-address = S3 のアドレスは http:// または https:// で始めてください
error-s3-header = 追加の S3 ヘッダーは Name=value の形式ですが、「{ $header }」はそうなっていません
error-keychain = システムのキーチェーンに保管できませんでした: { $reason }
error-not-built = この Hoard は { $feature } なしでビルドされています
error-openai-auth-unreachable = auth.openai.com に接続できませんでした
error-openai-unexpected = OpenAI から予期しない応答がありました
error-openai-answered = OpenAI の応答は { $status } でした: { $reason }
error-chatgpt-id-token-not-jwt = ID トークンが JWT ではありません
error-chatgpt-id-token-issuer = ID トークンの発行元が { $expected } ではなく { $issuer } です
error-chatgpt-id-token-audience = ID トークンは別のアプリ向けです
error-chatgpt-id-token-expired = ID トークンの有効期限が切れています
error-chatgpt-id-token-nonce = ID トークンはこのサインインのものではありません
error-chatgpt-no-state = アドレスに state がありません。アドレス全体をコピーしてください
error-chatgpt-not-started = このサインインはここで開始されたものではないか、開始から 15 分以上経っています。設定からやり直してください。
error-chatgpt-canceled = サインインはキャンセルされました
error-chatgpt-refused = ChatGPT がサインインを拒否しました: { $reason }
error-chatgpt-no-code = アドレスにサインインコードがありません。アドレス全体をコピーしてください
error-chatgpt-other-registration = ChatGPT がこのサーバーの別の登録に対して応答しました。サインインをやり直してください
error-chatgpt-other-registration-desktop = ChatGPT が Hoard の別のコピーに対して応答しました。サインインをやり直してください
error-chatgpt-not-registered = ChatGPT が Hoard の登録を完了しませんでした。サインインをやり直してください
error-chatgpt-code-used = サインインコードは使用済みか、有効期限が切れています。もう一度サインインしてください
error-chatgpt-refused-code = ChatGPT がサインインを拒否しました（{ $code }）
error-chatgpt-no-id-token = ChatGPT から ID トークンが送られませんでした
error-chatgpt-plan-not-allowed = サインインしましたが、プランの利用が許可されませんでした。もう一度サインインして許可するか、代わりに API キーを使ってください。
error-chatgpt-problem = ChatGPT: { $problem }
error-chatgpt-not-signed-in = ChatGPT にサインインしていません。設定 → AI タグ付け からサインインしてください
error-chatgpt-refresh-later = ChatGPT は今サインインを更新できませんでした（{ $code }）。後でもう一度試します
error-chatgpt-signed-out-problem = ChatGPT がこのサーバーをサインアウトしました（{ $code }）。プランでタグ付けを続けるには、もう一度サインインしてください。
error-chatgpt-signed-out-problem-desktop = ChatGPT が Hoard をサインアウトしました（{ $code }）。プランでタグ付けを続けるには、もう一度サインインしてください。
error-chatgpt-signed-out = ChatGPT がこのサーバーをサインアウトしました（{ $code }）。設定 → AI タグ付け からもう一度サインインしてください
error-chatgpt-signed-out-desktop = ChatGPT が Hoard をサインアウトしました（{ $code }）。設定 → AI タグ付け からもう一度サインインしてください
error-openai-api-unreachable = api.openai.com に接続できませんでした
error-openai-broke-off = OpenAI からの応答が途中で切れました
error-chatgpt-kept-refusing = OpenAI が ChatGPT のサインインを拒否し続けました。設定 → AI タグ付け からもう一度サインインしてください
error-chatgpt-request-failed = リクエストに失敗しました
error-chatgpt-cut-off = 応答が途中で打ち切られました（{ $reason }）
error-chatgpt-cut-off-no-reason = 応答が途中で打ち切られました（理由は示されていません）
error-openai-ended-early = OpenAI からの応答が完了前に終わりました
error-chatgpt-usage-limit = ChatGPT プランの Hoard 用の利用枠を当面使い切りました。上限の確認や変更は { $url } で行えます
error-chatgpt-not-eligible = この ChatGPT アカウントまたはワークスペースは、プランを他のアプリで使えません。代わりに API キーを使ってください。
error-chatgpt-usage-unavailable = ChatGPT は今プランの利用状況を確認できませんでした。後でもう一度試します
error-chatgpt-unsupported = ChatGPT プランでの利用は、このモデルでは { $param } に対応していません
error-chatgpt-unsupported-images = ChatGPT プランでの利用は、このモデルでは { $param } に対応していません。画像を扱えるモデルを選ぶか、サムネイルの送信をオフにしてください
error-chatgpt-unsupported-part = ChatGPT プランでの利用は、このモデルではリクエストの一部に対応していません
error-chatgpt-port = port は、ブラウザーが Hoard に接続するポートです
error-chatgpt-paste-address = http://127.0.0.1 で始まるアドレス全体を貼り付けてください
error-too-many-hashes = 一度に指定できるハッシュは { $max } 個までです
error-credits-pack = パック { $key }
error-credits-collection = コレクション { $key }
error-format-too-long = フォーマットが長すぎます
error-not-started = サーバーが起動していません
error-not-started-desktop = Hoard が起動していません
error-not-format-file = フォーマットのファイルではありません: { $name }
error-format-name = 名前には A～Z の英字か 0～9 の数字が必要です
error-format-miss-name = フォーマットのファイルに { $file } は含まれません
error-format-miss-store = フォーマットはストアのファイルとして { $file } を扱いません（require を参照）
error-format-miss-title = フォーマットは { $file } からタイトルを見つけられません
error-cant-download-as = .{ $ext } ファイルは { $format } としてダウンロードできません
error-only-images-resize = サイズを変更できるのは画像だけです
error-https-no-certificate = 先に証明書とその鍵を貼り付けるかアップロードしてください
error-https-no-cert-found = 証明書が見つかりません。-----BEGIN CERTIFICATE----- で始まるテキストを貼り付けてください
error-https-no-key-found = 秘密鍵が見つかりません。-----BEGIN PRIVATE KEY----- で始まるテキストを貼り付けてください
error-https-several-keys = 秘密鍵が複数あります。証明書に対応するものだけを貼り付けてください
error-https-key-password = 鍵がパスワードで保護されています。パスワードなしの鍵を指定してください（openssl pkey -in key.pem -out plain.pem）
error-https-cert-not-pem = 証明書が有効な PEM ではありません
error-https-key-not-pem = 秘密鍵が有効な PEM ではありません
error-https-key-mismatch = 鍵が証明書に対応していません。チェーンを指定した場合は、サーバーの証明書を先頭にしてください
error-https-unusable = 証明書または鍵を使用できません
error-https-expired = この証明書は { $date } に有効期限が切れました
error-https-not-yet-valid = この証明書は { $date } まで有効になりません
error-https-unreadable = Hoard が読める証明書ではありません
error-https-bad-name = 「{ $name }」は証明書に含められるアドレスではありません
error-https-test-timed-out = テスト接続がタイムアウトしました
error-https-test-failed = テスト接続に失敗しました
error-https-no-ca = Hoard はまだ認証局を作成していません
error-https-unavailable = このサーバーでは HTTPS を利用できません
error-https-certificate-mode = 証明書は「自分の証明書」と一緒に使います
error-https-test = テスト接続で証明書が機能しませんでした: { $reason }
error-nothing-to-retry = 再試行できるものはありません
error-ai-unreachable = { $url } に接続できませんでした
error-ai-key-refused = { $url } が API キーを拒否しました（{ $status }）
error-ai-answered = { $url } の応答は { $status } でした: { $reason }
error-ai-not-json = { $url }/models が JSON で応答しませんでした
error-model-server-refused = モデルサーバー: { $reason }
error-no-model-server = { $url } で応答するモデルサーバーがありません
error-not-llama-router = { $url } はルーターモードの llama.cpp サーバーではないため、モデルをダウンロードできません
error-model-download = { $model } をダウンロードできませんでした: { $reason }
error-model-delete = { $model } を削除できませんでした: { $reason }
error-unknown-kind = 不明なアセットの種類 { $kind }
error-watched-is-folder = 監視対象の保存場所は、このサーバー上のフォルダーです
error-cant-reach = { $path } に接続できません: { $reason }
error-folder-full-path = フォルダーのフルパスを指定してください
error-cant-create = { $path } を作成できません
error-cant-write = { $path } に書き込めません
error-cant-read = { $path } を読み取れません
error-overlaps-location = 保存場所 { $name }（{ $path }）と重なっています
error-overlaps-data = Hoard のデータフォルダー（{ $path }）と重なっています
error-overlaps-cache = Hoard のキャッシュフォルダー（{ $path }）と重なっています
error-not-watched = { $name } は監視フォルダーではありません
error-watched-no-kinds = 監視フォルダーには新しいファイルが入らないため、変更する種類がありません
error-keep-catch-all = 代わりに別の保存場所を受け皿にしてください
error-location-holds-files = { $name } にはまだファイルがあります。先に他の保存場所へ移動してください（POST /api/admin/locations/{ $id }/empty）
error-location-unreachable = { $name } に接続できないため、まだファイルがあるかどうか Hoard には分かりません
error-relocate-running = すでに保存場所の間でファイルを移動中です。完了してからもう一度お試しください
error-watched-not-moved = { $name } は監視フォルダーです。Hoard はそのファイルを移動しません
error-no-other-location = ファイルの移動先となる別のライブラリの保存場所がありません。先に追加してください
error-full-path = フルパスを指定してください
error-pick-folder = フォルダーを選んでください
error-task-running = 「{ $task }」はすでに実行中です
error-job-cant-stop = 「{ $job }」は開始後に停止できません
error-job-not-found = このジョブはもう待機中でも実行中でもありません
error-task-cant-stop = 「{ $task }」は途中で停止できません
error-task-not-running = 「{ $task }」は実行されていません
error-token-account-gone = このトークンのアカウントは削除されているため、お気に入りも検索もありません
error-favorites-too-many = 一度に 10,000 件までです
error-saved-search-name = 保存する検索には 80 文字以内の名前が必要です
error-saved-search-too-long = その検索は長すぎて保存できません
error-hoard-seen = 宝の山に記録できるアセットの種類は 32 種類までで、それぞれ小文字の名前が必要です
error-news-seen = 新着情報に記録できる確認済みの項目は 256 件までで、それぞれ小文字、数字、ハイフンの名前が必要です
error-texture-pattern-map = テクスチャ名のパターンには { "{" }map{ "}" } が必要です。ないと、マテリアルのすべてのマップが同じ名前になります
error-texture-pattern-fields = テクスチャ名のパターンには { "{" }name{ "}" }、{ "{" }map{ "}" }、{ "{" }size{ "}" } を使えます
error-texture-name-chars = テクスチャ名に < > : " / \ | ? * は使えません
error-texture-map-type = { $role } というマップの種類はありません
server-role-base-color = カラー
server-role-normal = 法線
server-role-normal-dx = 法線（DirectX）
server-role-roughness = ラフネス
server-role-gloss = グロス
server-role-metalness = メタルネス
server-role-ao = アンビエントオクルージョン
server-role-orm = ORM
server-role-mra = MRA
server-role-rma = RMA
server-role-height = ハイト
server-role-bump = バンプ
server-role-cavity = キャビティ
server-role-specular = スペキュラー
server-role-opacity = 不透明度
server-role-emissive = エミッシブ
server-role-translucency = 半透明
error-texture-suffix-missing = { $map } マップにサフィックスを指定してください
error-texture-suffix-chars = { $map } マップのサフィックスに < > : " / \ | ? * は使えません
error-texture-ending-missing = 独自の末尾にはそれぞれ、探す末尾を指定してください
error-texture-ending-chars = 独自の末尾に < > : " / \ | ? * は使えません
error-texture-ending-twice = { $ending } が独自の末尾に 2 回含まれています
error-oauth-no-client-id = このリンクには client_id がありません。
error-oauth-unknown-app = このアプリはここに登録されていません（または登録が解除されています）。アプリから接続をやり直してください。
error-oauth-redirect = アプリが、登録していないアドレスへの戻りを求めました。
error-oauth-response-type = Hoard が発行するのはサインインコード（response_type=code）だけです。
error-oauth-pkce = Hoard にサインインするには、アプリが S256 の PKCE を使う必要があります。
error-light-preview-images = 軽量プレビューがあるのは画像だけです
error-no-light-preview = 軽量プレビューがありません: { $reason }
error-no-frame-sheet = フレームシートがありません: { $reason }
error-thumbnail-source = 不明なサムネイルのソース: { $source }
error-thumbnail-too-big = その画像はサムネイルには大きすぎます
error-thumbnail-models-only = ブラウザーで描いたサムネイルを使えるのはモデルだけです
error-motion-2d-only = ブラウザーで録画した動くサムネイルを使えるのは 2D アニメーションだけです
error-not-a-picture = Hoard が読める画像ではありません: { $reason }
error-project-name = プロジェクトには 200 文字以内の名前が必要です
error-project-too-big = 1 つのプロジェクトのアセットは 100 万件までです
error-project-too-many-at-once = 一度に 100,000 件までです
error-server-name = { $max } 文字以内の 1 行の名前を選んでください
error-tool-setting = { $tool }: オフ、自動、またはパスの指定から選んでください
error-ai-model = AI サービスが使うモデルを選んでください
error-public-address = 公開アドレスは http:// または https:// で始めてください
error-update-hook-address = 更新時に呼び出すアドレスは http:// または https:// で始めてください
error-update-hook-auth = Authorization ヘッダーに改行などの制御文字は使えません
error-no-soundfont = サーバーの { $path } に SoundFont がありません
error-no-soundfont-desktop = { $path } に SoundFont がありません
error-soundfont-bad = { $name } は MIDI の再生に使える SoundFont ではありません: { $reason }
error-workers = バックグラウンドワーカー: 1～{ $max }
error-unreal-workers = Unreal の同時変換数: 1～{ $max }
error-workers-free-memory = 追加のジョブごとに空けておくメモリ: 最大 { $max }%
error-db-log-limit = データベースのログ: { $min } 以上、または 0 で空にしない
# Refusing to resume paused background work. $free and $need are sizes such as "1.2 GB".
error-resume-low-disk = 空き容量は { $free } しかありません。{ $need } 以上空けてから再開してください。
error-resume-cache-full = Hoard のキャッシュはまだ上限に達しています: { $limit } 中 { $used }。設定 → パフォーマンス で上限を上げるか、容量を空けてから再開してください。
error-ai-batch = AI リクエストあたりのアセット数: 1～200
error-conversion-cache = 変換済みダウンロード: 100 MB 以上
error-cache-limit = キャッシュの上限: { $min } 以上
error-motion-fps = 動くサムネイルのフレームレートは 12、24、30 fps のいずれかです
error-thumb-size = サムネイルのサイズは 128 または 256 ピクセルです
error-backup-keep = 定期バックアップ：保持数は 1〜{ $max } です
error-backup-copy-to = 定期バックアップ：{ $path } はサーバー上のフォルダーではありません（フルパスで指定してください）
error-conversion-keep-days = 変換ルール: 元のファイルの保存期間は 1〜{ $max } 日の範囲で指定してください
error-conversion-target = 変換ルール: Hoard はファイルを { $format } に変換できません
error-conversion-no-source = 変換ルール: 各ルールには変換する形式が 1 つ以上必要です
# $ext is a file extension, like obj; $format is what it would become, like glb.
error-conversion-source = 変換ルール: .{ $ext } ファイルは { $format } に変換できません
error-conversion-twice = 変換ルール: .{ $ext } が 2 つのルールに含まれています
error-conversion-cant-undo = このファイルはルールで変換されたものではないか、元のファイルが削除されています。
error-conversion-path-taken = 現在 { $path } には別のファイルがあるため、元のファイルをそこに戻せません。
error-limits-zero = 上限を 0 にはできません
error-settings-object = 設定の JSON オブジェクトが必要です
error-bad-setting = 不正な設定: { $reason }
error-auth-default-role = 既定のロールは view、edit、admin のいずれかです
error-auth-session-hours = セッションの長さは 1 時間～1 年です
error-auth-settings = 不正な認証設定: { $reason }
error-ldap-settings = 不正な LDAP 設定: { $reason }
error-ldap-no-server = ディレクトリサーバーのアドレスを追加してください
error-ldap-base-dn = ユーザーのエントリーがある場所（ベース DN）を指定してください
error-ldap-username-attribute = サインインに使う名前を持つ属性を指定してください
error-ldap-bind-dn = ユーザーを検索するアカウントを指定するか、匿名で検索してください
error-ldap-ca-cert = 認証局が PEM 証明書（-----BEGIN CERTIFICATE-----）ではありません
error-ldap-empty-server = ディレクトリサーバーのアドレスが空です
error-ldap-server-form = { $server }: ディレクトリサーバーのアドレスは host:port、ldap://…、ldaps://… のいずれかの形式です
error-ldap-not-starttls = { $server }: それは StartTLS ではなく LDAPS です
error-ldap-no-certificate = 証明書が含まれていません
error-ldap-password-again = ユーザーを検索するアカウントのパスワードをもう一度入力してください。保存済みのパスワードは、指定されたサーバーにしか送られません
error-ldap-unreachable = どのディレクトリサーバーにも接続できませんでした（{ $reasons }）
error-ldap-no-anonymous = ディレクトリが匿名でのユーザー検索を許可していません（{ $reason }）
error-ldap-bind-failed = ユーザーを検索するアカウントがサインインできませんでした（{ $reason }）
error-ldap-search = { $base } の下で { $name } を検索中
error-ldap-group-search = { $base } の下で { $name } のグループを検索中
error-ldap-several = ディレクトリ内の { $count } 件のエントリーが { $name } に一致します。ユーザーフィルターを絞り込んでください
error-ldap-password-check = ディレクトリが { $name } のパスワードを確認しませんでした（{ $reason }）
error-ldap-wrong-password = ディレクトリに、そのパスワードの { $name } はいません
error-oauth-client-id = プロバイダーが Hoard 用に発行したクライアント ID を指定してください
error-oauth-addresses = 認可アドレスとトークンアドレスは https:// で始めてください
error-oauth-userinfo-address = ユーザー情報アドレスは https:// で始めてください
error-oauth-username-claim = ユーザーの名前を持つクレームを指定してください
error-oauth-secret-again = クライアントシークレットをもう一度入力してください。保存済みのシークレットは、指定されたトークンアドレスにしか送られません
error-oauth-issuer = 発行者（issuer）は https:// で始めてください
error-oauth-discovery-unreachable = { $url } に接続できませんでした: { $reason }
error-oauth-discovery-status = { $url } の応答は { $status } でした
error-oauth-discovery-bad = { $url } はディスカバリードキュメントではありません
error-oauth-discovery-incomplete = { $url } に認可アドレスとトークンアドレスが記載されていません
error-signin-no-group = { $name } は Hoard を使えるグループに入っていません
error-signin-other-source = { $name } という Hoard アカウントがすでにあり、別の方法でサインインします
error-signin-other-subject = { $name } という Hoard アカウントが、プロバイダーの別の人のためにすでにあります
error-signin-no-account = { $name } にはまだ Hoard アカウントがありません。管理者が 設定 → アカウント で追加できます
error-signin-bad-name = その名前は Hoard アカウントにできません（64 文字以内）
error-oauth-off = OAuth でのサインインはオンになっていません
error-oauth-bad-authorization-address = 認可アドレスが有効ではありません
error-oauth-refused = プロバイダーがサインインさせませんでした: { $reason }
error-oauth-no-code = プロバイダーがサインインせずに戻しました
error-oauth-expired = サインインに時間がかかりすぎたか、別の場所で開始されました。もう一度お試しください
error-oauth-no-claim = プロバイダーがあなたが誰かを示しませんでした（{ $claim } クレームがありません）
error-oauth-no-sub = プロバイダーがあなたが誰かを示しませんでした（sub または id クレームがありません）
error-oauth-token-unreachable = プロバイダーのトークンアドレスに接続できませんでした
error-oauth-token-refused = プロバイダーがサインインを完了しませんでした: { $reason }
error-oauth-no-access-token = プロバイダーからアクセストークンが送られませんでした
error-oauth-userinfo-unreachable = プロバイダーのユーザー情報アドレスに接続できませんでした
error-oauth-userinfo-refused = プロバイダーが、誰がサインインしたかを示しませんでした（{ $status }）
error-oauth-userinfo-not-json = プロバイダーのユーザー情報が JSON ではありません
error-format-no-name = name が空です
error-format-no-files = files が空です。["*.json"] のように、フォーマットが読むファイルを指定してください
error-format-empty-selector = 空です
error-format-unopened-bracket = 開き括弧のない閉じ括弧があります
error-format-unclosed-bracket = 括弧が閉じられていません
error-format-empty-step-dots = 空のステップがあります（ドットが 2 つ続いているか、先頭か末尾にドットがあります）
error-format-unclosed-except = !( が閉じられていません
error-format-unclosed-filter = [ が閉じられていません
error-format-after-filters = { $step } のキーとフィルターの後に { $rest } があります
error-format-except-needs-glob = !(…) は * を含むキーの後に置きます
error-format-except-not-glob = !(…) は { $key } ではなく、* を含むキーの後に置きます
error-format-empty-step = 空のステップがあります
error-format-not-a-filter = [{ $filter }] はフィルターではありません。[]、[key=value|other]、[array]、[string]、[number]、[bool]、[object] のいずれかを使ってください
error-format-filter-needs-value = [{ $filter }] にはキーと値が必要です
error-store-search-empty = 検索するものがありません。パックの名前を入力してください
error-update-hook-not-set = 先に呼び出すアドレスを設定してください
error-upload-stalled = { $path } のアップロードが止まりました。その部分をもう一度送ってください
error-upload-busy = { $path } はすでに書き込み中です
error-upload-incomplete = { $count } 個のファイルが不完全です。例: { $files }
error-upload-no-files-listed = ファイルがありません
error-upload-not-part = { $path } はアップロード { $id } に含まれていないか、アップロードが閉じられています
error-bad-path = 不正なパスです
error-upload-part-offset = { $offset } は { $path } のパートの開始位置ではありません
error-upload-interrupted = アップロードが中断されました: { $reason }
error-upload-part-long = { $path } のパート { $part } が { $len } バイトより長くなっています
error-upload-part-short = { $path } のパート { $part }: { $len } バイトのはずが { $got } バイトでした
error-upload-file-long = { $path } が宣言より大きくなっています
error-upload-file-short = { $path }: { $len } バイトのはずが { $got } バイトでした
error-upload-complete = アップロードはすでに完了しています
error-already-imported = 「{ $name }」としてインポート済みです

## サーバーのテキスト

server-store-place-readme = README
server-store-place-folders = フォルダー
server-store-why-linked = パックの { $place } にリンクがあります
server-store-why-same-title = パックの { $place } とタイトルが同じです
server-store-why-by = 作者は { $author } で、パックの { $place } に名前があります
server-store-why-meshes = メッシュの数がパックとほぼ同じです（{ $count }）
server-store-why-textures = テクスチャの数がパックとほぼ同じです（{ $count }）
server-chatgpt-revoke-failed = ここではサインアウトしましたが、OpenAI に伝えられませんでした。確実にするには、ChatGPT の 設定 → セキュリティとログイン → ChatGPT でサインイン で Hoard の接続を解除してください。
server-chatgpt-signed-in-title = ChatGPT にサインインしました
server-chatgpt-signed-in = Hoard はサインインしました。AI タグ付けで ChatGPT プランを使えるようになりました。
server-chatgpt-signed-in-as = Hoard は { $email } としてサインインしました。AI タグ付けで ChatGPT プランを使えるようになりました。
server-chatgpt-not-finished-title = サインインが完了していません
server-chatgpt-other-computer = 別のコンピューターの Hoard からサインインを始めた場合は、このページのアドレスをアドレスバーからコピーし、そちらの Hoard の設定に貼り付けてください。
server-back-to-settings = 設定に戻る
server-issues-pack = 追加できなかったパック
server-issues-pack-blurb = パックを削除してもう一度追加するか、開いて中身を確認してください。
server-issues-damaged = 破損または消失した保存ファイル
server-issues-damaged-blurb = 「ファイルの破損を確認」で見つかりました。バックアップから復元するかパックをもう一度追加してから、「ファイルの破損を確認」をもう一度実行してください。
server-issues-folder = 読み取れない監視フォルダー
server-issues-folder-blurb = フォルダーをまた読み取れるようになるまで、そのパックはそのままにしておきます。
server-issues-missing = フォルダーがなくなった監視パック
server-issues-missing-blurb = フォルダーが一時的にオフラインなだけの場合に備えて、各パックは 3 日間残してから削除します。
server-issues-job = 失敗したバックグラウンドジョブ
server-issues-job-blurb = 再試行すると、ジョブを最初からやり直します。
server-issues-file = 開けなかったファイル
server-issues-file-blurb = Hoard はこれらを開くことも保存することもできませんでした。監視パックは次のスキャンで再試行します。すでにライブラリにあるファイルは以前の状態のままです。
server-issues-unpack = 展開できなかったアーカイブ
server-issues-unpack-blurb = それぞれ普通のファイルとしてパックに残しているため、中身はライブラリに入っていません。
server-issues-read = Hoard が解釈できなかったファイル
server-issues-read-blurb = ライブラリには入っていますが、読み取りで得られる情報、タグ、サムネイルがありません。
server-issues-render = サムネイルの描画に失敗したモデル
server-issues-render-blurb = サムネイルがありません。ビューアーで開けば表示できることがあり、そこでサムネイルを保存できます。
server-issues-convert = Blender で変換できなかったモデル
server-issues-convert-blurb = GLB のコピーがないため、3D で表示できません。
server-issues-unreal = 変換できなかった Unreal パッケージ
server-issues-unreal-blurb = パックの Unreal ページに残りのパッケージがあります。
server-issues-reformat = 変換ルールで変換できなかったファイル
server-issues-reformat-blurb = 元のまま残されています。
server-issues-materials = マテリアルを特定できなかったパック
server-issues-materials-blurb = テクスチャはすべてありますが、マテリアルにまとめられていません。
server-issues-material-thumb = サムネイルのないマテリアル
server-issues-material-thumb-blurb = マテリアルは見つかりましたが、プレビューを描画できませんでした。
server-issues-store-files = 読み取れなかったストアファイル
server-issues-store-files-blurb = パックの入手元ストアのファイル（Megascans の JSON など）で、パックの名前とタグを決めるものです。
server-issues-scan-again = 再スキャン
server-issues-retry = 再試行
server-issues-reanalyze = パックを再解析
server-issues-convert-again = 再変換
server-issues-look-again = もう一度調べる
server-issues-read-again = もう一度読み取る
server-issues-blob-missing = 保存ファイルがなくなっています。
server-issues-blob-damaged = 保存ファイルが保存時の内容と一致しません。破損しています。
server-issues-folder-gone = フォルダー「{ $folder }」が見つかりませんでした。
server-job-a-pack = パック
server-job-ingest = { $pack } を取り込み中
server-job-retag = { $pack } のタグを付け直し中
server-job-llm-tag = AI で { $pack } にタグ付け中
server-job-convert = Blender で { $pack } を変換中
server-job-unreal = { $pack } の Unreal パッケージを変換中
server-job-reformat = 変換ルールに従って { $pack } のファイルを変換中
server-job-scan = 監視フォルダーをスキャン中
server-job-relocate = ライブラリの保存場所の間でファイルを移動中
server-job-looks = 色と見た目を分析中
server-job-sounds = サウンドを聴いて分析中
server-job-embed = 画像の内容を学習中
server-job-hear = サウンドの聞こえ方を学習中
server-job-materials = { $pack } のマテリアルを検出中
server-job-songs = { $pack } の曲を検索中
server-job-read-files = { $pack } のファイルを読み取り中
server-job-measure = { $pack } のモデルを計測中
server-job-see-through = { $pack } の透過画像を描き直し中
server-job-placement = モデルの置き方を計算しています
server-job-store-lookup = ストアページを検索中
server-maintenance-backup = データベースをバックアップ
server-maintenance-backup-blurb = データベース（パック、タグ、メモ、コレクション、設定）の整合性のとれたコピーを、その隣の backups フォルダーに作ります。ライブラリのファイルは含まれません。ファイルは一度保存すると変わらないので、どのファイル同期ツールでもバックアップできます。
server-maintenance-scrub = ファイルの破損を確認
server-maintenance-scrub-blurb = 保存したファイルをすべて読み戻してフィンガープリントと照合し、ディスクや NAS で劣化したり消えたりしたファイルを見つけます。大きなライブラリでは時間がかかります。
server-maintenance-reanalyze = すべてのパックを再解析
server-maintenance-reanalyze-blurb = このバージョンの Hoard ですべてのファイルを読み直し、サムネイル、プレビュー、詳細、ルールによるタグを作り直します。自分で行った編集は残り、AI には再度問い合わせません。
server-maintenance-clear-cache = 変換キャッシュを消去
server-maintenance-clear-cache-blurb = 「形式を指定してダウンロード」の変換で残したファイル（次に求められたときに作り直します）と、中断された処理が残したものを削除します。
server-maintenance-gc = 未使用のファイルを削除
server-maintenance-gc-blurb = 完全に削除したパックのファイルなど、もうどこからも参照されていない保存ファイルを削除します。
server-update-no-address = 呼び出すアドレスが設定されていません
server-update-no-answer = 30 秒以内に応答がありません

## 設定: 外観

appearance-language = 言語
appearance-language-auto = ブラウザーの言語（{ $name }）
appearance-scheme = ライトかダークか
appearance-scheme-system = システム
appearance-size-section = 文字と余白
appearance-text-size = 文字の大きさ
appearance-text-small = 小
appearance-text-normal = 標準
appearance-text-large = 大
appearance-density = 余白
appearance-density-comfortable = ゆったり
appearance-density-compact = コンパクト
appearance-tiles = タイル
appearance-tiles-what = ライブラリの各タイルが画像のほかに表示するもの。
appearance-tile-names = 名前
appearance-tile-details = 種類とサイズ（ピクセル、長さ、三角形）
appearance-tile-badges = 画像上のファイル形式
appearance-tile-motion = ポインターを重ねている間はアニメーションを再生
appearance-tile-motion-always = ポインターを重ねていなくても常にアニメーションを再生
appearance-top-bar = 上部バー
appearance-top-bar-what = 使わないものは非表示にできます。非表示にしても / で検索ボックスに移動でき、{ $keys } でコマンドパレットを開けます。
appearance-top-activity = バックグラウンド処理
appearance-top-theme = ライト／ダークの切り替え
appearance-top-mic = 検索ボックスのマイク（音を出して似た音を探す）
appearance-top-slash = 検索ボックスの / のヒント
appearance-top-palette = コマンドパレットのボタン（{ $keys }）
appearance-news = 新着情報
appearance-news-what = Hoard の新しいものには、確認するまできらめく金色の点が付き、上部バーにまとめて表示されます。確認済みの項目はアカウントに記録されます。
appearance-news-point-out = 新しいものを知らせる

## ルート

root-unreachable = Hoard サーバーに接続できませんでした: { $error }
root-unreachable-desktop = Hoard が応答していません: { $error }
root-desktop-reopen = このウィンドウはサインアウトされました。続けるには Hoard を閉じてもう一度開いてください。
root-try-again = 再試行
root-lazy-connect = アプリ接続
window-minimize = 最小化
window-maximize = 最大化
window-restore = 元に戻す (縮小)
window-close = 閉じる

## アプリ: ライブラリ、上部バー、フィルター

app-lazy-settings = 設定
app-lazy-archive = アーカイブ
app-lazy-shortcuts = ショートカット
app-lazy-setup = セットアップ
app-lazy-explorer = メッシュエクスプローラー
app-lazy-palette = コマンドパレット
app-lazy-bulk-edit = 一括編集
app-lazy-news = 新機能
app-lazy-pack-details = パックの詳細
app-theme-system = システムのテーマに合わせる
app-theme-light = ライトテーマ
app-theme-dark = ダークテーマ
app-color-red = 赤
app-color-orange = オレンジ
app-color-yellow = 黄
app-color-green = 緑
app-color-teal = ティール
app-color-blue = 青
app-color-purple = 紫
app-color-pink = ピンク
app-color-brown = 茶
app-color-sand = サンド
app-color-gray = グレー
app-color-slate = スレート
app-color-black = 黒
app-color-white = 白
app-color-swatch = { $color }: { $lower }を多く含むアセット
app-color-any = すべての色
app-color-pick = 任意の色を選ぶ
app-color = 色
app-music = 音楽
app-tempo = BPM
app-tempo-min = 最小
app-tempo-max = 最大
app-tempo-min-title = このテンポ以上の音楽 (1 分あたりの拍数。半分や倍のテンポも含む)
app-tempo-max-title = このテンポ以下の音楽 (1 分あたりの拍数)
app-key = 調
app-key-any = すべての調
app-key-major = 長調
app-key-minor = 短調
app-key-mix = ミックスできる調も含める
app-key-mix-title = 平行調と、5 度上下の調。DJ が一緒にミックスする調です
app-imitation-placeholder = whooom, pew, krssh
app-imitation-title = 音をそのまま文字で書いてください (例: whooom)。形が似た音から並びます
app-imitation-record = マイクに向かって音を出してください。形が似た音から並びます
app-imitation-stop = 録音を停止
app-imitation-heard = あなたの音
app-imitation-mic-failed = マイクから録音できませんでした: { $error }
app-retry = 再試行
app-undo = 元に戻す
app-search-failed = 検索に失敗しました: { $error }
app-unreachable = サーバーに接続できませんでした: { $error }
app-unreachable-desktop = Hoard が応答していません: { $error }
app-forget-project-title = { $name } を忘れますか？
app-forget-project-body = 次の hoard sync で再び知らされるまで、Hoard はその { $count } 件のアセットの使用先としてこのプロジェクトを表示しなくなります。プロジェクト自体は何も変わりません。
app-forget-project-confirm = 忘れる
app-forget-project-failed = { $name } を忘れられませんでした: { $error }
app-forget-project-label = プロジェクト { $name } を忘れる
app-forget-project = このプロジェクトを忘れる
app-save-name-like = { $name } に似たもの
app-save-name-favorites = お気に入り
app-search-saved = 「{ $name }」を保存しました。フィルターの「自分用」にあります
app-search-updated = 「{ $name }」を更新しました
app-rank-alike = 似ている順
app-rank-color = 色の多い順
app-rank-match = 一致度順
app-rank-imitation = 音が近い順
app-sort = 並べ替え
app-sort-name = 名前
app-sort-created = 作成日
app-sort-updated = 更新日
app-sort-size = サイズ
app-sort-rating = 評価
app-sort-newest-first = 新しい順
app-sort-oldest-first = 古い順
app-sort-a-to-z = A→Z
app-sort-z-to-a = Z→A
app-sort-largest-first = 大きい順
app-sort-smallest-first = 小さい順
app-sort-best-rated-first = 評価の高い順
app-sort-lowest-rated-first = 評価の低い順
app-collection-added = { $count } 件のアセットを { $name } に追加しました
app-collection-add-failed = コレクションに追加できませんでした: { $error }
app-collection-removed = { $name } から { $count } 件を外しました
app-collection-remove-failed = コレクションから外せませんでした: { $error }
app-unit-added =
    { $count ->
       *[other] { $count } 件のアセット
    }を { $name } に追加しました
app-unit-removed = { $name } から { $count } 件を外しました
app-unit-made =
    { $count ->
       *[other] { $count } 件のアセット
    }からユニット { $name } を作成しました
app-unit-show = 表示
app-ns-subject = 対象
app-ns-style = スタイル
app-ns-theme = テーマ
app-ns-material = 材質
app-ns-map = PBR マップ
app-ns-color = 色
app-ns-mood = ムード
app-ns-genre = ジャンル
app-ns-license = ライセンス
app-ns-res = 解像度
app-ns-duration = 長さ
app-ns-poly = ポリゴン数
app-ns-format = フォーマット
app-ns-weight = 重さ
app-ns-tech = 技術情報
app-ns-blender = Blender のバージョン
app-ns-depth = ビット深度
app-ns-ucs = サウンドカテゴリー（UCS）
app-ns-bpm = テンポ
app-ns-root = ルート音
app-ns-level = ラウドネス
app-ns-ue = Unreal クラス
app-ns-engine = エンジン
app-ns-extracted = 復元したソース
app-ns-script = 文字体系
app-bulk-failed = { $count } 件のアセットを変更できませんでした: { $error }
# Copying the tags of the asset with the keyboard on it (C), to paste onto others (V).
app-tags-copied = { $count } 個のタグをコピーしました
app-tags-copy-none = { $name } にはコピーできるタグがありません
# Pasting (V) with nothing copied, or with copied text that isn't a list of tags.
app-tags-paste-none = コピーされたタグがありません。アセットで C を押すと、そのタグをコピーできます。
# Pasting tags that every one of the assets already has.
app-tags-paste-had = { $count } 件のアセットにはすでにそのタグがあります
# After pasting: $count tags were added to $assets assets.
app-tags-pasted = { $assets } 件のアセットに { $count } 個のタグを追加しました
app-bulk-untagged = { $count } 件のアセットから { $tag } を外しました
app-bulk-tagged = { $count } 件のアセットに { $tag } を付けました
app-bulk-review = 確認済みにする
app-bulk-review-title = 選択したアセットを確認済みにします。以後、ルールと AI はタグに手を加えません
app-bulk-unreview = 未確認に戻す
app-bulk-unreview-title = 選択したアセットの確認済みを解除
app-bulk-reviewed = { $count } 件のアセットを確認済みにしました
app-bulk-unreviewed = { $count } 件のアセットの確認済みを解除しました
app-bulk-accept = 推測タグを残す
app-bulk-accept-title = 選択したアセットにルールと AI が付けたタグをすべて自分のタグとして残す
app-bulk-accepted = { $count } 件のアセットの推測タグを残しました
app-credits-failed = クレジットを作成できませんでした: { $error }
app-archived-assets = { $count } 件のアセットをアーカイブしました
app-archived-one = { $name } をアーカイブしました
app-open-failed = そのアセットを開けませんでした: { $error }
app-unnamed-pack = パック
app-unnamed-collection = コレクション
app-unnamed-unit = ユニット
app-unnamed-asset = アセット
app-home-version = Hoard { $version } — ライブラリに戻る
app-home = ライブラリに戻る
app-search-label = アセットを検索
app-search-placeholder = 名前、パス、タグを検索
# The search box's tooltip: what can be typed in it besides words. Keep the examples (rock, stone, moss, "dry moss") in
# the language, and keep the `or`, the minus and the quotes as they are: the search reads those.
app-search-syntax-title = 岩 or 石: どちらか · -苔: 除外 · "乾いた苔": この語をまとめて · pack:森: パック名で
app-alt-leave-out = Alt+クリックで除外
app-views = ビュー
app-library = ライブラリ
app-packs = パック
app-packs-working = { $count } 件処理中
app-update-title = Hoard { $version } がリリースされました（このサーバーは { $current }）。新しいイメージまたはバイナリを取得して再起動してください。データベースは自動でアップグレードされます。
app-update = 更新
app-theme = テーマ
app-sign-in = サインイン
app-archive-title = アーカイブ: { $contents }
app-archive = アーカイブ
app-settings = 設定
app-palette-title = コマンドパレット（{ $keys }）
app-import-folder = フォルダーをインポート
app-add-files = ファイルを追加
app-add-files-short = 追加
app-add-more = その他の追加方法
app-more = その他
app-split-label = このフォルダーのインポート方法
app-split-before = { "" }
app-split-after = { " " }には { $count } 個のフォルダーまたはアーカイブがあります。
app-split-each = それぞれを個別のパックとしてインポート（{ $count }）
app-split-one = 1 つのパックとしてインポート
app-cancel = キャンセル
app-filters = フィルター
app-done = 完了
app-yours = 自分用
app-favorites = お気に入り
app-needs-review = 要確認
app-needs-review-title = まだ誰も確認していないアセットのみ（ほかの絞り込みと併用できます）
# A filter in the Filters column: only assets with at least as many stars as the one picked beside it.
app-rated = 評価
# Each of the five stars beside Rated, and what picking it keeps.
app-rated-min =
    { $count ->
       *[other] 星 { $count } つ以上
    }
# The star picked now, which picked again shows assets of any rating.
app-rated-any = もう一度クリックですべての評価を表示
app-forget-search-label = 保存した検索 { $name } を忘れる
app-forget-search = この検索を忘れる
# Beside each saved search in Filters: a house mark that makes it what the library opens to (only one is), and renaming it.
app-default-search-title = この検索でライブラリを開く
app-default-search-on-title = ライブラリはこの検索で開きます。クリックで解除します。
app-default-search-label = { $name } でライブラリを開く
app-rename-search = 名前を変更
app-rename-search-label = { $name } の新しい名前
app-projects-title = ここから hoard sync しているプロジェクトと、前回の同期の内容
app-projects = プロジェクト
app-project-synced = { $when }に同期
app-project-synced-by = { $when }に { $who } が同期
app-collections = コレクション
app-units = ユニット
app-units-title = キャラクターや小道具と、それを構成するアセット
app-no-filters = この検索に使えるフィルターはありません。
app-kind = 種類
app-facets-more = ほか { $count } 件
app-facets-fewer = 減らす
app-searching = 検索中…
app-searching-live = 検索中
app-asset-count = { $count } 件のアセット
app-clear-all = すべてクリア
app-save-name-label = この検索の名前
app-save-name-placeholder = 名前を付ける
app-save = 保存
app-save-search-title = この検索をフィルターの「自分用」に残す
app-save-search = 検索を保存
# Beside Save search, after a saved search was chosen and then changed: keep the changes in that saved search instead.
# Save search then reads "Save as new".
app-update-search = 「{ $name }」を更新
app-update-search-title = 現在の選択をこの保存した検索に反映する
app-save-search-new = 新規として保存
app-select-title = 複数のアセットを選んで、まとめてタグ付け、分類、コレクションへの追加、ダウンロード、アーカイブを行います（X または Ctrl+クリック）
app-select = 選択
app-explore-title = これらのモデルを 3D で見て回る
app-fronts-title = モデルを正面から表示して、向きが間違っているものを見つける
app-tile-size = タイルのサイズ
app-supporting-title = glTF のバッファー、マテリアルライブラリ、マテリアルのマップ、1 つのモデルだけが使うマテリアル、モデルを説明するストアファイルです。それらを使うものをダウンロードすると一緒に含まれます。 スプライトシートのページと、パックに個別の画像としてもあるそのスプライトは、シートと一緒に表示されます。 パックに複数の形式であるアセットは、Hoard がいちばんよく読める形式で一度だけ表示されます。
app-supporting-hidden = サポートファイル { $count } 件を非表示中
app-takes-stacked = ファイルにまとめたほかのクリップ: { $count }
app-takes-title = アニメーションクリップが多いファイルは、その数を示す 1 枚のタイルとして表示されます。「表示」で各クリップを個別に一覧できます。クリップ名で検索すればどちらでも見つかります。
app-supporting-show = 表示
app-supporting-shown = サポートファイルを含めて表示中
app-supporting-hide = 非表示
app-folders = フォルダー
app-folders-title = パックをディスク上にあったとおり、フォルダーごとに見る
app-folders-label = パックのフォルダー
app-welcome-title = このページのどこにでもアセットパックをドロップしてください
app-welcome-before = zip、tarball、フォルダー、個別のファイル、どれでも使えます。Hoard はそれらを展開し、すべてのファイルをハッシュで 1 回だけ保存し、サイズ、長さ、ポリゴン数を読み取って、すべてにタグを付けます。たとえば{ " " }
app-welcome-example-1 = grass footsteps
app-welcome-example-2 = pbr stone
app-welcome-or = { " " }や{ " " }
app-welcome-after = { " " }のように検索できます。
app-welcome-import-folder = フォルダーをインポート
app-welcome-choose-files = ファイルを選ぶ
app-none-similar = { $name } によく似たものはまだほかにありません。
app-none = 一致するものはありません。
app-none-query = 「{ $query }」に一致するものはありません。
app-none-imitation = 「{ $word }」に近い形の、測定済みの音はまだありません。
app-none-heard = あなたの音に近い形の、測定済みの音はまだありません。
app-none-filters = このフィルターに一致するものはありません。
app-none-query-filters = このフィルターで「{ $query }」に一致するものはありません。
app-clear-search-filters = 検索とフィルターをクリア
app-loading-more = さらに読み込み中
app-keys-hint = 矢印キーで移動、Enter で開く、Space でサウンドを再生、X または Ctrl+クリックで複数選択（タッチ操作では長押し）。
app-resize-label = 詳細パネルのサイズを変更
app-resize-title = ドラッグでサイズ変更 · ダブルクリックで内容に合う幅に
app-selected-label = 選択したアセット
app-selected = { $count } 件を選択中
# The button on the bar of picked assets that opens the editor for all of them at once.
app-edit-selected = 編集…
app-edit-selected-title = すべてのタグとフィールドを変更 (E)
# Every match of the search is picked, including those not loaded yet.
app-selected-all =
    { $count ->
       *[other] { $count } 件の検索結果を選択中
    }
app-pick-assets = アセットを選ぶ
app-download-zip = zip をダウンロード
app-credits-title = これらの入手元パックの CREDITS.md: 作者、ライセンス、求められているクレジット表記
app-credits = クレジット
app-prefer-sources-title = Hoard が元ファイルを復元した Unreal の SoundWave とテクスチャ
app-prefer-sources = .uasset の代わりに復元した WAV/PNG（{ $count }）
bag-clear = 選択を解除
bag-glb-heading = モデルを GLB で
bag-glb-text = すべてのモデルを Y 軸を上・正面を前に向けた .glb ファイルにし、テクスチャはモデル共通の textures フォルダーに別ファイルとして入れます。それ以外のファイルはそのまま入ります。
bag-glb-download = GLB の zip をダウンロード
bag-plain-heading = ファイルをそのまま
bag-plain-text = 各ファイルを取り込んだときのまま、必要なファイルと一緒に、パックごとのフォルダーに入れます。
bag-remove = { $name } を選択から外す
bag-more = ほか { $count } 件
app-bulk-tag-label = 選択したアセットに付ける、または外すタグ
app-bulk-tag-placeholder = タグ
app-bulk-tag-add-title = 選択したすべてのアセットにこのタグを付ける
app-bulk-tag-add = 追加
app-bulk-tag-remove-title = 選択したすべてのアセットからこのタグを外す
app-bulk-tag-remove = 外す
app-remove-from-collection = { $name } から外す
app-make-song = 曲としてまとめる
app-make-song-title = 選んだサウンドをそれぞれパートとして 1 つの曲にします。曲も一緒に選ぶと、残りはその曲に入ります
app-make-unit = 選択からユニットを作成
app-make-unit-title = 最初に選んだモデルの名前が付き、そのモデルがメインのアセットになります。残りは種類ごとに入ります
app-remove-from-unit = { $name } から外す
app-unfavorite = お気に入りから外す
app-favorite = お気に入り
app-select-all = { $count } 件をすべて選択
# Picks every match of the search, including those not loaded yet, to edit them all.
app-select-matching =
    { $count ->
       *[other] { $count } 件の検索結果をすべて選択
    }
# The dialog that edits many picked assets at once (E). Its heading.
bulk-edit-title =
    { $count ->
       *[other] { $count } 件のアセットを編集
    }
# Its heading when editing every match of a search.
bulk-edit-title-all =
    { $count ->
       *[other] { $count } 件の検索結果をすべて編集
    }
bulk-edit-close = 閉じる
bulk-edit-tags = タグ
bulk-edit-tag-add = すべてにタグを追加
# Beside a tag: how many of the assets being edited have it, e.g. "3 of 12".
bulk-edit-tag-count = { $count } 件中 { $have } 件
bulk-edit-untick = すべてのチェックを外す
bulk-edit-untick-title = すべてのタグを外してから、残すものにチェックを入れます
# Editing every match of a search: the tags listed are only the most used among them.
bulk-edit-tags-most-used = その中でよく使われているタグ
# In a field whose value differs between the assets: each keeps its own unless something is typed.
bulk-edit-mixed = 値が異なります。変更しません
# In a field when editing every match of a search: each keeps its own unless something is typed.
bulk-edit-keep = 変更しません
# In a field that was emptied: saving clears it on all of them.
bulk-edit-cleared = すべてで消去
bulk-edit-reset = 元に戻す
bulk-edit-all-note = 未読み込みの結果を含むすべての検索結果が変更され、1 回の操作では元に戻せません。
bulk-edit-save =
    { $count ->
       *[other] { $count } 件の変更を保存
    }
bulk-edit-nothing = 変更はありません
bulk-edit-saved =
    { $count ->
       *[other] { $count } 件のアセットを更新しました
    }
app-archive-selected-title = アーカイブから復元するか完全に削除するまで、検索に表示されなくなります
app-drop-items = ドロップして { $count } 個の項目を追加
app-drop = ドロップして Hoard に追加
app-drop-hint = 最上位のファイルやフォルダーは、それぞれ個別のパックになります。ギガバイト単位でも大丈夫です。大きなファイルは接続が切れても再開します。

## コマンドパレット

palette-group-go-to = 移動
palette-group-actions = 操作
palette-group-theme = テーマ
palette-group-news = 新着情報
palette-news-show = 新着情報を表示
palette-news-mark-all = 新着をすべて確認済みにする
palette-news-keywords = 新着 新機能 お知らせ 変更 リリース 確認済み new news changes features release seen
palette-group-kinds = 種類
palette-group-packs = パック
palette-group-collections = コレクション
palette-group-units = ユニット
palette-group-projects = プロジェクト
palette-group-saved = 保存した検索
palette-group-assets = アセット
palette-hint-current = 使用中
palette-library = ライブラリ
palette-library-keywords = アセット グリッド ホーム assets grid home
palette-favorites = お気に入り
palette-favorites-keywords = スター 星 いいね starred stars liked
palette-packs = パック
palette-archive = アーカイブ
palette-archive-keywords = ゴミ箱 削除 復元 trash recycle bin deleted restore
palette-stats = ライブラリの統計
palette-stats-keywords = 統計 数 サイズ ディスク 容量 件数 statistics numbers size disk space count
palette-copies = ほぼ同じコピー
palette-copies-keywords = 重複 同じ 似た リサイズ 変換 無駄 容量 duplicates same similar resized converted wasted space dedupe
palette-search = 検索
palette-add-files = ファイルを追加…
palette-add-files-keywords = アップロード インポート upload import
palette-import-folder = フォルダーをインポート…
palette-import-folder-keywords = アップロード パック upload pack
palette-select-all = 表示中の { $count } 件をすべて選択
palette-select-all-keywords = チェック 選択 check
palette-select-several = 複数選択…
palette-select-several-keywords = 一括 複数 タグ アーカイブ bulk multiple tag archive
palette-archive-selected = 選択した { $count } 件をアーカイブ
palette-archive-selected-keywords = 削除 除去 ゴミ箱 delete remove trash
palette-edit-selected = 選択した { $count } 件を編集
# Words that find the action above when typed into the command palette.
palette-edit-selected-keywords = 一括変更 タグ カテゴリ ライセンス 評価
palette-paste-tags = コピーしたタグを選択中の { $count } 件に貼り付け
palette-clear-selection = 選択を解除
palette-clear-filters = フィルターをクリア
palette-clear-filters-keywords = リセット reset
palette-hide-supporting = サポートファイルを隠す
palette-show-supporting = サポートファイルを表示
palette-supporting-keywords = 法線 マップ ラフネス マスク normal maps roughness masks
palette-account = アカウントとアクセストークン
palette-account-keywords = パスワード ログイン ユーザー トークン password login user token api
palette-sign-out = サインアウト（{ $name }）
palette-sign-out-keywords = ログアウト log out logout
palette-sign-in = サインイン
palette-sign-in-keywords = ログイン アカウント パスワード log in login account password
palette-settings = 設定
palette-settings-keywords = 環境設定 ツール 管理者 タグ付け blender ffmpeg llm ai tagging unreal admin tools preferences
palette-shortcuts = キーボードショートカット
palette-shortcuts-keywords = ヘルプ キー help keys
palette-theme-keywords = テーマ 外観 モード theme appearance mode
palette-theme-variant-keywords = 外観 色 appearance color
palette-light-theme = ライトテーマ: { $name }
palette-dark-theme = ダークテーマ: { $name }
palette-kind-all = すべての種類（{ $kind }だけの表示をやめる）
palette-kind-only = { $kind }だけ
palette-title = コマンドパレット
palette-placeholder = アセットを検索、パックへ移動、コマンドを実行…
palette-results = 結果
palette-searching = 検索中…
palette-no-match = 「{ $query }」に一致するものはありません
palette-foot-move = 移動
palette-foot-run = 実行
palette-foot-shortcuts = すべてのショートカット

## キーボードショートカット

shortcuts-title = キーボードショートカット
shortcuts-close = 閉じる
shortcuts-anywhere = どこでも
shortcuts-palette = コマンドパレット: 検索、移動、実行
shortcuts-search = 検索
shortcuts-this-list = この一覧
shortcuts-escape = 閉じる、選択を解除する、または詳細を閉じる
shortcuts-library = ライブラリ
shortcuts-move = タイル間を移動（J と K でも可）
shortcuts-open = 詳細を開く
shortcuts-play-sound = サウンドを再生または停止
shortcuts-select = 選択または選択解除
shortcuts-favorite = お気に入りに追加、またはお気に入りから外す
shortcuts-reviewed = 確認済みにする、または解除する
shortcuts-tag = タグを追加
shortcuts-edit = 選択中のものを編集
shortcuts-copy-tags = タグをコピー
shortcuts-paste-tags = コピーしたタグを選択中のものに貼り付け
shortcuts-key-click = クリック
shortcuts-select-range = 範囲を選択
shortcuts-select-all = 表示中のものをすべて選択
shortcuts-sound-player = サウンドプレーヤー
shortcuts-play-pause = 再生または一時停止
shortcuts-skip = 戻すまたは送る
shortcuts-start-end = 先頭または末尾
shortcuts-image-inspector = 画像インスペクター
shortcuts-zoom = 拡大または縮小
shortcuts-fit = ウィンドウに合わせる
shortcuts-actual-pixels = 実際のピクセル
shortcuts-tile = 3×3 に並べて継ぎ目を確認
shortcuts-background = 次の背景
shortcuts-channel = 1 つのチャンネルを表示

## KindChips.vue

kinds-group = アセットの種類

## TagChip.vue

tag-title-with-source = { $tag }（{ $source }）
tag-source-human = 人が追加
tag-source-rule = オフラインのタグ付けによる
tag-source-meta = ファイルから測定
tag-source-ai = AI の提案
tag-remove = タグ { $tag } を外す
tag-accept = タグ { $tag } を残す
tag-accept-title = この推測を自分のタグとして残す
tag-reject-title = 外す。タグ付けは再び付けません
# In the list offered while typing a tag: before a tag nobody has used yet, which adding will create.
tag-suggest-new = 新しいタグ
# Heading over tags in use that look like the new one typed (a plural, another spelling, a typo).
tag-suggest-near = もしかして
# After a tag offered because what was typed is an old name that was merged into it.
tag-suggest-alias = 旧称 { $alias }

## ActivityIndicator.vue

activity-label-idle = バックグラウンド処理: 待機中
activity-label-running = バックグラウンド処理: { $running } 件実行中
activity-label-queued = バックグラウンド処理: { $running } 件実行中、{ $queued } 件待機中
activity-title = バックグラウンド処理
activity-unreachable = サーバーに接続できません
activity-unreachable-desktop = Hoard が応答していません
activity-empty = 実行中のものはありません。インポート、タグ付け、変換、zip のダウンロードは、処理中ここに表示されます。
activity-queued = 待機中
activity-stop = 「{ $what }」を停止
activity-stop-tagging = AI タグ付けをすべて停止 ({ $count })
activity-seconds = { $s } 秒
activity-minutes = { $min } 分
activity-hours = { $h } 時間 { $min } 分
activity-percent = { $pct }%

## AssetTile.vue

tile-triangles = { $count } 三角形
tile-takes = { $count } クリップ
tile-label = { $name }、{ $category }
tile-label-detail = { $name }、{ $category }、{ $detail }
tile-parts = { $count } パート
tile-play = { $name } を再生
tile-pause = { $name } を一時停止
tile-favorite = { $name } をお気に入りに追加
tile-in-favorites = お気に入りに追加済み
tile-add-favorite = お気に入りに追加（F）
tile-more-like = { $name } に似たもの
tile-more-like-this = これに似たもの
tile-select = { $name } を選択

## CollectionPicker.vue

collections-add = コレクションに追加
collections-menu = コレクション
collections-find-label = コレクションを探すか作成
collections-find-placeholder = コレクションを探すか、新しい名前を入力
collections-create = 作成
collections-empty = コレクションはまだありません。名前を入力して作成してください。
units-add = ユニットに追加
units-menu = ユニット
units-role-label = 役割
units-skin-label = どのスキンまたはバリエーションか
units-skin-placeholder = ラベル（赤、冬…）
units-find-label = ユニットを探すか名前を付ける
units-find-placeholder = ユニットを探すか、新しい名前を入力
units-create = 作成
units-empty = ユニットはまだありません。名前を入力して作成してください。
unit-role-main = メイン
unit-role-look = 見た目
unit-role-rig = リグ
unit-role-animation = アニメーション
unit-role-part = パーツ
unit-role-skin = スキン
unit-role-variant = バリエーション
unit-role-sound = サウンド
unit-role-extra = その他
unit-load-failed = ユニットを読み込めませんでした: { $error }
unit-change-failed = ユニットを変更できませんでした: { $error }
unit-member-removed = { $name } から { $asset } を外しました
unit-member-remove = { $name } から { $asset } を外す
unit-member-archived = アーカイブ内: 復元するまで検索に表示されません
unit-rename-label = ユニット名
unit-rename = 名前を変更
unit-delete = ユニットを削除
unit-delete-title = ユニット { $name } を削除しますか？
unit-delete-body =
    { $count ->
       *[other] { $count } 件のアセットはライブラリに残ります。
    }
unit-deleted = ユニット { $name } を削除しました
unit-count =
    { $count ->
       *[other] { $count } 件のアセット
    }
unit-empty = このユニットにはまだ何もありません。アセットの詳細から、それぞれ役割を選んで追加してください。

## FolderPicker.vue

folders-list = フォルダー
folders-close = 閉じる
folders-browse = 参照…
folders-up-title = 1 つ上のフォルダーへ
folders-up = 上へ
folders-this-computer = このコンピューター
folders-none = ここにはフォルダーがありません。

## LocationForm.vue

locations-mode-question = Hoard はこのフォルダーをどう扱いますか？
locations-mode-managed = 自分のものにする: Hoard がここにパックを保管する
locations-mode-managed-hint = アップロードやインポートしたパックはここにコピーされ、Hoard が整理して保ちます。このフォルダーはもう Hoard のものなので、中身には手を触れないでください。
locations-mode-watched = 見張る: パックはもうここにある
locations-mode-watched-hint = 中の各フォルダーが 1 つのパックになります。Hoard はファイルをその場で読み取り、変更、移動、削除は一切せず、新しいフォルダーが現れると取り込みます。
locations-folder-desktop = フォルダー
locations-folder-placeholder = パックが入っているフォルダー
locations-folder-hint-managed = フォルダーがなければ Hoard が作成します。Docker では、コンテナーにマウントしたフォルダーを指定します。
locations-folder-hint-managed-desktop = フォルダーがなければ Hoard が作成します。
locations-folder-hint-watched = Docker では、先にフォルダーをコンテナーにマウントしてから（読み取り専用で構いません）、ここで選んでください。
locations-folder-hint-watched-desktop = Hoard は読み取るだけで、中のものは何も変更しません。
locations-name = 名前
locations-name-placeholder-managed = ライブラリ
locations-name-placeholder-watched = マイパック
locations-files = ここに入れるファイル
locations-catch-all = 他の保存場所が受け取らないものもすべて
locations-kinds-hint = 新しいパックのファイルは、その種類にチェックを入れた保存場所に入ります。残りは受け皿に入ります。
locations-files-all = 今のところはすべてです。後で設定から保存場所を追加して、一部の種類（たとえば音楽）を別のディスクに送れます。
locations-first-watched-note = アップロードには Hoard が管理するライブラリが必要です。後で 設定 → ライブラリの保存場所 から追加できます。
locations-checking = フォルダーを確認中…
locations-add = 保存場所を追加
locations-cancel = キャンセル

## LocationsPanel.vue

locations-failed = { $what }: { $error }
locations-load-failed = ライブラリの保存場所を読み込めませんでした
locations-takes-and-rest = { $kinds }、およびその他すべて
locations-takes-rest = 他が受け取らないものすべて
locations-takes-everything = すべて
locations-takes-nothing = まだ何もありません
locations-save-failed = 保存場所を保存できませんでした
locations-unwatch-title = { $name } の監視をやめますか？
locations-unwatch-body = その { $count } 個のパックが、タグとメモと一緒に Hoard から外れます。フォルダー内のファイルには手を付けません。
locations-unwatch-body-empty = フォルダー内のファイルには手を付けません。
locations-unwatch = 監視をやめる
locations-remove-title = { $name } を削除しますか？
locations-remove-body = 中のファイルは、まず種類ごとに他の保存場所へ移動し、空になったら削除します。失われるものはありません。
locations-remove-body-only = ファイルがある場合は、先に移動先となる別の保存場所を追加してください。
locations-remove = 削除
locations-removed = { $name } を削除しました
locations-emptying = { $name } からファイルを移動中です。完了すると削除されます
locations-offline-title = { $name } に接続できません
locations-offline-body = オフラインの間はファイルを移動できません。それでも削除しますか？残っているファイルは見つからないものとして表示されます。
locations-remove-anyway = それでも削除
locations-remove-failed = { $name } を削除できませんでした
locations-rebalancing = 保存済みのファイルを、その種類を受け取る保存場所へ移動中
locations-rebalance-failed = ファイルを移動できませんでした
locations-scanned-never = 未スキャン
locations-scanned-now = たった今スキャン
locations-scanned-minutes = { $mins } 分前にスキャン
locations-scanned-hours = { $hours } 時間前にスキャン
locations-scanned-date = { $date }にスキャン
locations-scan-failed = { $name } をスキャンできませんでした
locations-watching = { $name } を監視中
locations-added = { $name } を追加しました
locations-loading = 読み込み中…
locations-managed-title = Hoard が管理するライブラリ
locations-watched-title = 監視フォルダー
locations-managed-hint = アップロードとインポートはここにコピーされます。各保存場所はチェックを入れた種類を受け取り、残りは受け皿が受け取ります。
locations-watched-hint = パックのフォルダーをその場でインデックスします。Hoard は中のファイルを一切変更せず、15 分ごとにフォルダーの追加と削除を確認します。
locations-managed-empty = まだないため、アップロードの置き場所がありません。下で追加してください。
locations-reachable = 接続可能
locations-unreachable-now = 現在接続できません
locations-catch-all-tag = 受け皿
locations-packs = { $count } 個のパック
locations-unreachable = 接続できません
locations-scanning = スキャン中…
locations-scan = 今すぐスキャン
locations-edit = 編集
locations-catch-all-locked = これを変更するには、別の保存場所を受け皿にしてください
locations-edit-hint-before = 今後追加するファイルに適用されます。保存済みのファイルを移動するには、下の
locations-edit-hint-after = を使ってください。
locations-save = 保存
locations-rebalance = 保存済みのファイルを合わせて移動
locations-rebalance-hint = 保存場所が受け取る種類を変更した後に使います。保存済みのファイルが、その種類の新しい保存場所へ移動します。
locations-add-title = 保存場所を追加
locations-add-hint = 一部の種類のファイル用の別のディスク、または既存のパックのフォルダーです。
locations-kind-question = どんな保存場所ですか？
locations-kind-folder = フォルダー
locations-kind-folder-hint = コンテナーにマウントしたディスクや NAS の共有フォルダー、または Dropbox、Google Drive、OneDrive、iCloud Drive が同期しているフォルダー。Hoard はそこにファイルを保管することも、すでにあるパックを見守ることもできます。
locations-kind-folder-hint-desktop = このコンピューター、別のディスク、NAS の共有フォルダー、または Dropbox、Google Drive、OneDrive、iCloud Drive が同期しているフォルダー。Hoard はそこにファイルを保管することも、すでにあるパックを見守ることもできます。
locations-kind-s3-hint = Amazon S3 または同様のサービスのバケット: Backblaze B2, Cloudflare R2, Wasabi, MinIO, Garage。Hoard はそこにファイルを保管します。
locations-s3-title = S3 ストレージ
locations-s3-hint = s3://bucket-name の保存場所は、このサービスのバケットです。AWS のほか、S3 互換のサービス（Backblaze B2、Cloudflare R2、Wasabi、MinIO、NAS 上の Garage）も使えます。
locations-bucket = バケット
locations-bucket-hint = すでに存在するバケットの名前。上のキーで、一覧の取得、読み取り、書き込みができる必要があります。
locations-s3-endpoint = アドレス
locations-s3-endpoint-placeholder = AWS なら空欄。例: https://s3.eu-central-003.backblazeb2.com
locations-s3-region = リージョン
locations-s3-access-key = アクセスキー ID
locations-s3-secret-key = シークレットアクセスキー
locations-s3-headers = 追加ヘッダー
locations-s3-headers-placeholder = 1 行に 1 つ Name=value（Cloudflare Access 用など）
locations-s3-kept = 保存済み（入力すると置き換え）
locations-s3-secrets = キーとヘッダーはサーバーの設定と一緒に保管され、二度と表示されません。
locations-s3-secrets-desktop = キーとヘッダーはこのコンピューターのキーチェーンに保管され、二度と表示されません。
locations-s3-saved = S3 ストレージを保存しました
locations-s3-save-failed = S3 ストレージを保存できませんでした
locations-add-more = 保存場所を追加…

## IssuesPanel.vue

issues-failed = { $what }: { $error }
issues-load-failed = 問題を読み込めませんでした
issues-started = { $count } 件をやり直しました。
issues-retry-failed = 再試行できませんでした
issues-dismiss-failed = 閉じられませんでした
issues-dismiss-all-title = { $count } 件をすべて閉じますか？
issues-dismiss-all-body = 「{ $title }」をクリアします。再び問題が起きた場合は、また表示されます。
issues-dismiss-all = すべて閉じる
issues-just-now = たった今
issues-minutes-ago = { $mins } 分前
issues-hours-ago = { $hours } 時間前
issues-loading = 読み込み中…
issues-none = 問題は起きていません。
issues-action-all = すべて{ $action }
issues-open-asset = 開く
issues-open-pack = パックを表示
issues-open-locations = ライブラリの保存場所
issues-where-before = 場所:
issues-where-after = { "" }
issues-times = { $count } 回
issues-starting = 開始中…
issues-dismiss-named = { $title } を閉じる
issues-dismiss = 閉じる
issues-show-fewer = 表示を減らす
issues-show-all = { $count } 件をすべて表示
issues-not-listed = ほか { $count } 件は表示していません。

## archive.ts

archive-anyway = それでもアーカイブ
archive-failed = アーカイブできませんでした: { $error }
archive-undo = 元に戻す
archive-restore-failed = 復元できませんでした: { $error }
archive-count-packs-and-assets = { $packs } 個のパックと { $assets } 件のアセット
archive-count-packs = { $packs } 個のパック
archive-count-assets = { $assets } 件のアセット
archive-count-nothing = なし

## ArchiveView.vue

archive-load-failed = アーカイブを読み込めませんでした: { $error }
archive-warning-with-uses = { $uses }{ $body }
archive-restored = { $what }を復元しました
archive-purged = { $what }を完全に削除しました
archive-purge-failed = 削除できませんでした: { $error }
archive-purge-title = { $name } を完全に削除しますか？
archive-purge-pack-body = その { $count } 件のアセットと { $size } のファイルも削除されます（他のパックと共有しているファイルを除く）。元に戻せません。
archive-purge = 完全に削除
archive-purge-asset-body = 他のアセットと共有していない限り、そのファイルは解放されます。元に戻せません。
archive-empty-title = アーカイブを空にしますか？
archive-empty-body = { $what }が完全に削除され、そのファイルは解放されます。元に戻せません。
archive-empty = アーカイブを空にする
archive-title = アーカイブ
archive-intro = アーカイブしたパックとアセットは、検索、件数、タグ一覧に含まれません。復元するか、完全に削除して容量を空けてください。
archive-loading = 読み込み中…
archive-is-empty = アーカイブは空です
archive-is-empty-hint = パックやアセットをアーカイブすると、復元するか完全に削除するまでここで待機します。
archive-packs = パック
archive-assets = アセット
archive-asset-count = { $count } 件のアセット
archive-archived = { $when }にアーカイブ
archive-from = 入手元: { $pack }
archive-restore = 復元
archive-show-more = さらに表示（残り { $count } 件）

## mine.ts

projects-favorite-add-failed = お気に入りに追加できませんでした: { $error }
projects-favorite-remove-failed = お気に入りから外せませんでした: { $error }
projects-save-search-failed = 検索を保存できませんでした: { $error }
projects-forget-search-failed = { $name } を削除できませんでした: { $error }
projects-change-search-failed = { $name } を変更できませんでした: { $error }

## projects.ts

projects-list-and = { $items }、{ $last }
projects-list-separator = 、
projects-use = { $name }（{ $files }）
projects-use-more = ほか { $count } 件
projects-other = ほか { $count } 個のプロジェクト
projects-usage-title-one = { $name } がこれを使っています
projects-usage-title = { $count } 個のプロジェクトがこれを使っています
projects-usage-body-one = { $list } で使われています。次の hoard sync でそこから外されます。
projects-usage-body = { $list } で使われています。それぞれ次の hoard sync でそこから外されます。

## uploader.ts

upload-network-error = ネットワークエラー
upload-no-reply = { $seconds } 秒間応答なし
upload-retrying = { $what } を再試行中（{ $attempt }/{ $attempts }）: { $error }
upload-gave-up = { $what }: { $attempts } 回試しましたが失敗しました（{ $error }）
upload-failed-plain = 失敗しました
upload-already-imported = インポート済み
upload-part-failed = アップロードに失敗しました（{ $status }）
upload-batch = { $count } 個のファイルのまとまり
upload-batch-failed = まとまりの送信に失敗しました（{ $status }）
upload-finish = アップロードの完了処理

## UploadQueue.vue

upload-eta-seconds = 残り { $s } 秒
upload-eta-minutes = 残り { $min } 分
upload-eta-hours = 残り { $h } 時間
upload-queue = インポート
upload-importing = { $count } 個のパックをインポート中
upload-bytes-of = { $sent } / { $total }
upload-rate = { $size }/s
upload-waiting = 待機中
upload-unpacking = アップロード完了、展開中
upload-already = すでにライブラリにあります
upload-stopped = 停止しました
upload-files-of = { $done } / { $total } 個のファイル
upload-resumed = 再開しました。{ $size } はすでに送信済みでした
upload-skipped = まったく同じファイルが「{ $name }」としてインポート済みのため、スキップしました。
upload-error = { $error }。進行状況は保存されています。再試行するか、後で同じファイルをもう一度ドロップしてください。
upload-retry = 再試行
# $name is the pack the library has already that these files go into.
upload-update = 「{ $name }」を更新
upload-copy = コピーとしてインポート
# $name is the pack the library has already that the upload goes into.
upload-into = すでにライブラリにある「{ $name }」に入ります。新しいファイルは追加され、変更されたファイルは置き換えられます。
upload-own-pack = 別のパックにする
upload-dismiss = 閉じる
upload-cancel = キャンセル
upload-minimize = 最小化
upload-expand = インポートを表示
upload-pill = { $count } 件をインポート中 · { $percent }%
upload-pill-stopped = 停止: { $count }
upload-interrupted = 中断されました
upload-resume = 再開
upload-resume-all = すべて再開
upload-resume-hint-folder = 同じフォルダーをもう一度選ぶか、ページにドロップすると、止まったところから続けます。
upload-resume-hint-file = 同じファイルをもう一度選ぶか、ページにドロップすると、止まったところから続けます。
upload-not-same = 同じファイルではないため、何も再開されませんでした。
upload-permission-denied = ブラウザーにファイルを再び読み取る許可がありませんでした。代わりにファイルを選んでください。

## PacksView.vue

packs-rename-failed = 名前を変更できませんでした: { $error }
packs-collection-deleted = コレクション { $name } を削除しました
packs-delete-failed = 削除できませんでした: { $error }
packs-status-uploading = アップロード中（受信済みのファイル）
packs-status-ingesting = 展開とタグ付け中
packs-status-analyzing = LLM がタグ付け中
packs-status-ready = 完了
packs-status-failed = 失敗
packs-retag-failed = タグの付け直しを開始できませんでした: { $error }
packs-read-files-failed = パックのファイルを読み取れませんでした: { $error }
packs-context-load-failed = パックのストア情報を読み込めませんでした: { $error }
packs-undo-store-failed = ストアページを外せませんでした: { $error }
packs-context-save-failed = ストア情報を保存できませんでした: { $error }
packs-unreal-load-failed = Unreal の変換状況を読み込めませんでした: { $error }
packs-unreal-discard-title = 元のファイルを破棄しますか？
packs-unreal-discard-body = { $name } の元の .uasset ファイルは、変換後に削除されます。マテリアルグラフなど、Unreal でしか使えないデータは完全に失われます。
packs-unreal-discard-confirm = 変換して破棄
packs-unreal-convert-failed = 変換を開始できませんでした: { $error }
packs-unreal-fact-converted = { $done } 件を Unreal から変換済み
packs-unreal-fact-packages = { $left } 個の Unreal パッケージ
packs-unreal-fact-both = { $done } 件を Unreal から変換済み、{ $left } 件はパッケージのまま
packs-thumbs-canceled = { $total } 件中 { $done } 件でキャンセルしました
packs-thumbs-drew = { $count } 個のモデルを描画しました
packs-thumbs-result = { $lead }: { $improved } 件のサムネイルを置き換えました。
packs-thumbs-result-failed = { $lead }: { $improved } 件のサムネイルを置き換え、{ $failed } 件は描画できませんでした。
packs-archived = { $name } とその { $count } 件のアセットをアーカイブしました
packs-blobs-bad = { $count } 個のファイルが前回の整合性チェックに失敗しました。
packs-collections = コレクション
packs-browse-named = { $name } を閲覧
packs-collection-name = コレクション名
packs-save = 保存
packs-cancel = キャンセル
packs-assets = { $count } 件のアセット
packs-updated = { $date }に更新
packs-collection-download = ダウンロード（.zip）
packs-collection-credits = クレジット
packs-collection-credits-title = これらのアセットの入手元パックの作者、ライセンス、求められているクレジット表記
packs-rename = 名前を変更
packs-delete = 削除
packs-packs = パック
packs-empty = パックはまだありません。このページのどこかに zip やフォルダーをドロップして追加してください。
packs-find = パックを探す
packs-find-placeholder = 名前、ストア、ライセンス、タグでパックを探す
packs-sort = 順序
packs-sort-new = 新しい順
packs-sort-old = 古い順
packs-sort-size = 大きい順
packs-sort-assets = アセットの多い順
packs-sort-count = アセット数
packs-sort-smallest = 小さい順
packs-sort-fewest = アセットの少ない順
packs-with-kind = 含む種類
packs-kind-any = すべての種類
packs-count = { $count } 個のパック
packs-state = 状態
packs-state-any = すべての状態
packs-state-working = 処理中
packs-state-failed = 失敗
packs-state-untagged = 説明がまだないもの
packs-state-unlicensed = ライセンス未記入
packs-store = ストア
packs-store-any = すべてのストア
packs-store-from = { $store } から
packs-store-none = ストアページなし
packs-shown-of = { $total } 件中 { $shown } 件
packs-clear = クリア
packs-no-match = 一致するパックはありません。
packs-clear-all = 検索とフィルターをクリア
packs-pack-name = パック名
packs-thumbs-drawing = このブラウザーでサムネイルを描画中…
packs-thumbs-drawing-count = このブラウザーでサムネイルを描画中: { $total } 件中 { $done } 件…
packs-thumbs-stopped = 停止しました: { $error }
packs-thumbs-none = ここにあるモデルはすべて、すでにテクスチャ込みで描画したサムネイルがあります。
packs-dismiss = 閉じる
packs-license = ライセンス: { $license }
packs-license-tier = ライセンス: { $license }（{ $tier }）
packs-license-not-found = 見つかりません
packs-from-before = 入手元:
packs-from-after = { "" }
packs-added = { $date }に追加
pack-panel-label = このパックについて
pack-panel-hide = パックの詳細を隠す
pack-cover-previous = 前の画像
pack-cover-next = 次の画像
pack-cover-picture = 画像 { $n }/{ $count }
pack-panel-kinds = 中身
pack-panel-all = すべてのパック
packs-download = パックをダウンロード（.zip）
packs-store-details = ストア情報
packs-more-named = { $name } のその他の操作
packs-more = その他
# The small button on a pack's card that opens its details beside the cards. $name is the pack's name.
packs-about-named = { $name } について
# A notice above the packs when background work stopped because the server's disk filled up.
packs-paused-disk = インポートを一時停止中: ディスクがいっぱいです
# The same notice when the server ran out of memory.
packs-paused-memory = インポートを一時停止中: サーバーのメモリが足りなくなりました
packs-paused-cache = インポートを一時停止中: Hoard のキャッシュが上限に達しました
packs-paused-cache-what = 待機中の処理はキューに残り、キャッシュが上限を下回ると自動で再開します。途中で止まった処理がある場合は、設定 → パフォーマンス で上限を上げるか、容量を空けてから再開してください。
packs-paused-what = 待機中の処理はキューに残り、中断したところから続きます。容量を空けてから再開してください。
packs-paused-resume = 再開
packs-rename-more = 名前を変更…
packs-retag-rules = オフラインのタグ付けを再実行
packs-retag-llm = LLM のタグ付けを再実行
packs-make-thumbs = このブラウザーでサムネイルを作成
packs-make-thumbs-title = 各モデルを見えない 3D ビューアーで 1 つずつ開き、サーバーのものより良い場合はその画像をサムネイルにします
packs-make-thumbs-title-desktop = 各モデルを見えない 3D ビューアーで 1 つずつ開き、Hoard が作ったものより良い場合はその画像をサムネイルにします
packs-read-files = パックのファイルを読み直す
packs-credits = クレジットをダウンロード
packs-credits-title = CREDITS.md: パックの作者、ライセンス、求められているクレジット表記
packs-unreal-open = Unreal コンテンツを変換…
packs-archive = パックをアーカイブ
packs-unreal-intro = Hoard は Unreal パッケージを自分で読み取り、中身を普通のファイルとして保存します。テクスチャは PNG または EXR、サウンドは WAV、マテリアルは JSON になります。変換したファイルはパッケージと置き換わり、タグ、リンク、コレクションを引き継ぎます。
packs-unreal-converted =
    { $count ->
       *[other] 件を変換済み
    }
packs-unreal-converted-kept =
    { $count ->
       *[other] 件を変換済み（うち { $kept } 件は元のファイルを保持）
    }
packs-unreal-pending =
    { $count ->
       *[other] 件はまだ確認していません
    }
packs-unreal-needs-editor =
    { $count ->
       *[other] 件は Unreal Editor を待っています
    }
packs-unreal-unsupported =
    { $count ->
       *[other] 件は一般的なフォーマットがありません
    }
packs-unreal-failed =
    { $count ->
       *[other] 件は失敗しました
    }
packs-unreal-reasons = パッケージが残っている理由
packs-unreal-editor-before = メッシュとアニメーションには Unreal Editor が必要です。Unreal をインストールしたマシンで次を実行してください:
packs-unreal-editor-command = hoard unreal-worker --editor <UnrealEditor-Cmd へのパス>
packs-unreal-editor-after = 。FBX として書き出し、結果をここにアップロードします。
packs-unreal-discard = 変換後に元の .uasset ファイルを破棄
packs-unreal-discard-hint = 容量を空けます。マテリアルグラフなど、Unreal でしか使えないデータは失われます。
packs-unreal-drop = 一般的なフォーマットのないパッケージを削除
packs-unreal-drop-hint = ブループリント、レベル、その他エンジン専用のアセットです。
packs-unreal-convert = 変換
packs-context-hint-before = パックの入手元と、販売者による説明です。LLM のタグ付けはすべてのファイルと一緒にこれを読むので、「120 ice and fire spells」のようなストアの説明があると、
packs-context-hint-after = { " " }などに名前を付けやすくなります。
packs-store-auto = 自動で見つかりました。パック自体がこのページを示しています。
packs-store-not-this = これではない
packs-lookup-label = ストアで検索する語句
packs-lookup-placeholder = ストアでのパックの名前
packs-lookup-searching = 検索中…
packs-lookup-search = ストアを検索
packs-lookup-hide = 隠す
packs-lookup-clues = パックのファイルから: { $clues }。
packs-lookup-also = { $queries } でも検索しました。
packs-lookup-quoted = 「{ $query }」
packs-lookup-nothing = Fab、itch.io、Kenney、OpenGameArt に似たものはありません。語句を減らすか変えてみてください。
packs-lookup-use = 使う
# Clicking Use on a store match lays it out field by field: what Store details has now beside what the store says,
# each with a checkbox to take it or leave it.
packs-review-now = 現在
packs-review-store = ストアの内容
packs-review-same = 同じ
packs-review-read-page = 保存時にページから読み込む
packs-review-take =
    { $count ->
       *[other] { $count } 件の項目を入力
    }
packs-lookup-searched = { $date }に検索しました。
packs-lookup-again = もう一度検索
packs-lookup-again-after = { "" }
packs-lookup-unreachable = 今回は { $stores } に接続できませんでした。
packs-lookup-also-look = 次も探してください:
packs-lookup-links-and = { " " }と{ " " }
packs-lookup-browser-only = （ブラウザーでしか検索できません）。見つけたページのアドレスを下に貼り付けてください。
packs-lookup-open = ストアで探す…
packs-store-placeholder = Fab、itch.io、Humble Bundle…
packs-seller = 販売者
packs-seller-placeholder = 作った人
packs-license-label = ライセンス
packs-license-placeholder = Fab Standard License、CC BY 4.0…
packs-license-tier-label = ライセンスの種別
packs-license-tier-placeholder = Personal、Professional…
# A checkbox under the license: on Save, the pack's assets with a license of their own go by the pack's instead.
packs-own-licenses =
    { $count ->
       *[other] { $count } 件のアセットに独自のライセンスがあります：パックのライセンスに合わせる
    }
packs-store-page = ストアページ
packs-store-text = ストアの説明
packs-store-text-placeholder = 掲載テキストを貼り付けるか、空のままにするとストアページから取得します。
packs-store-text-fetch = 保存するとストアページから説明を取得します。
packs-readme = パック内で見つかった README
packs-save-retag = 保存して LLM のタグ付けを再実行

## AssetDetail.vue

asset-lazy-3d-viewer = 3D ビューアー
asset-lazy-text = テキスト
asset-lazy-text-viewer = テキストビューアー
asset-lazy-image-viewer = 画像ビューアー
asset-lazy-material-preview = マテリアルのプレビュー
asset-lazy-material-viewer = マテリアルビューアー
asset-lazy-sprite-player = スプライトプレーヤー
asset-lazy-sheet-view = スプライトシートビューアー
asset-rel-texture = テクスチャ
asset-rel-buffer = ジオメトリデータ
asset-rel-material = マテリアルファイル
asset-rel-animation = アニメーション
asset-rel-library = リンクされたファイル
asset-rel-guess = 関連している可能性
asset-rel-sidecar = ストア情報
asset-rel-variant = バリエーション
asset-rel-sprite = スプライト
asset-rel-sample = サンプル
asset-rel-options = インポート設定
asset-role-map = { $role } マップ
asset-maps-count = { $count } 個のマップ
asset-needs = 必要なもの
asset-animations = アニメーション
asset-sprites = スプライト
asset-used-by = 使用元
asset-loose-sprites = 個別のファイルとしても
asset-in-sheet = スプライトシート内
asset-other-formats = ほかの形式
asset-shown-as = ライブラリでの表示
asset-conversion-failed = 変換に失敗しました
asset-as-converting = 変換中…
asset-as-converting-percent = 変換中… { $percent }%
asset-as-queued = 待機中…
asset-download = ダウンロード
asset-download-heading = ダウンロード
asset-as-label = 形式を指定してダウンロード
asset-as-toggle = その他のダウンロード方法
asset-as-original = { $format }（元のフォーマット）
asset-as-pack-files = パック内のファイル
asset-as-size = サイズ
asset-as-full-size = 元のサイズ
asset-as-up-to = 最大 { $size } px
asset-as-hint = サイズか別のフォーマットを選んでください
asset-meta-size = サイズ
asset-meta-length = 長さ
asset-meta-sample-rate = サンプルレート
asset-meta-channels = チャンネル
asset-meta-mono = モノラル
asset-meta-stereo = ステレオ
asset-meta-bit-depth = ビット深度
asset-meta-bits = { $bits } ビット
asset-meta-color-space = 色空間
# How a texture's engine reads its values: "sRGB" (not translated), or this: used as they are, as for roughness.
asset-meta-linear = リニア
asset-meta-level = レベル
asset-meta-level-value = ピーク { $peak } dBFS、RMS { $rms } dBFS
asset-meta-level-clips = ピーク { $peak } dBFS、RMS { $rms } dBFS、クリップあり
asset-meta-loop = ループ
asset-meta-loop-value = { $start }～{ $end }
asset-meta-playback = 再生
asset-meta-one-shot = ワンショット
asset-meta-envelope = エンベロープ
asset-meta-envelope-times = アタック { $attack }、テール { $tail }
asset-meta-envelope-hit = 打撃音
asset-meta-envelope-swell = 盛り上がり
asset-meta-envelope-sustained = 持続音
asset-meta-tone = 音色
asset-meta-tone-value = 明るさ { $khz } kHz、ノイズ { $noise }%
asset-meta-pitch = ピッチ
asset-meta-pitch-rises = { $octaves } オクターブ上昇
asset-meta-pitch-falls = { $octaves } オクターブ下降
asset-meta-loops-cleanly = 継ぎ目なくループ
asset-meta-tempo = テンポ
asset-meta-tempo-heard = 約 { $bpm } BPM、聴き取りによる
asset-meta-tempo-heard-or = 約 { $bpm } BPM (または { $alt })、聴き取りによる
asset-meta-key = 調
asset-meta-key-value = { $key } ({ $camelot })
asset-meta-key-heard = { $key }、聴き取りによる
music-key-major = { $note } 長調
music-key-minor = { $note } 短調
asset-meta-root-note = ルート音
asset-meta-cue-markers = キューマーカー
asset-meta-library = ライブラリ
asset-meta-keywords = キーワード
asset-meta-title = タイトル
asset-meta-artist = アーティスト
asset-meta-album = アルバム
asset-meta-genre = ジャンル
asset-meta-made-with = 作成ソフト
asset-meta-generator = 生成ツール
asset-meta-everything-with = タグ { $tag } が付いたものをすべて表示
asset-meta-saved-with = 保存したアプリ
asset-meta-color-mode = カラーモード
asset-meta-layers = レイヤー
asset-meta-range = 範囲
asset-meta-hdr = HDR（プレビューはトーンマッピング済み）
asset-meta-format = フォーマット
asset-meta-large-document = 大きいドキュメント（PSB）
asset-meta-ai = AI
asset-meta-ai-made = 生成 AI で作成
asset-meta-ai-edited = 生成 AI で編集
asset-meta-ai-how-metadata = メタデータ
asset-meta-ai-how-generator = 生成ツールの設定
asset-meta-ai-how-iptc = IPTC のデジタルソースタイプ
asset-meta-ai-says = { $made }（{ $how } による）
asset-meta-ai-by-says = { $made }（{ $by }、{ $how } による）
asset-meta-provenance = 来歴
asset-meta-c2pa = C2PA コンテンツクレデンシャルあり
asset-meta-compression = 圧縮
asset-meta-note = メモ
asset-meta-maps = マップ
asset-meta-sizes =
    { $count ->
       *[other] サイズ
    }
asset-meta-triangles = 三角形
asset-meta-vertices = 頂点
asset-meta-meshes = メッシュ
asset-meta-materials = マテリアル
asset-meta-animations = アニメーション
asset-meta-skins = スキン
asset-meta-import-options = インポート設定
asset-meta-unreal-asset = Unreal アセット
asset-meta-unreal-saved-with = { $class }、UE { $engine } で保存
asset-meta-package = パッケージ
asset-meta-cooked = クック済み（ゲームビルド）: プレビューとソースは取り除かれています
asset-meta-tiling = タイリング
asset-meta-seamless = 両方向にシームレス
asset-meta-analysis-error = このファイルを完全には読み取れませんでした: { $error }
asset-copy-blocked = コピーできませんでした: ブラウザーにブロックされました
asset-save-error = 保存できませんでした: { $error }
asset-tag-removed = { $tag } を外しました
asset-tag-restored = { $tag } を戻しました
asset-tags-added = タグ { $count } 件を追加しました
asset-tags-accepted = 推測タグ { $count } 件を残しました
asset-reviewed = 確認済み
asset-reviewed-on-title = 確認済み: ルールと AI はタグに手を加えません。クリックで解除（R）
asset-reviewed-off-title = 確認済みにして、ルールと AI がタグに手を加えないようにする（R）
asset-reviewed-on = 確認済みにしました
asset-reviewed-off = 確認済みを解除しました
# $name is an asset's name.
asset-reviewed-on-named = { $name } を確認済みにしました
asset-reviewed-off-named = { $name } の確認済みを解除しました
asset-undo = 元に戻す
asset-play-error = このファイルを再生できませんでした: { $error }
asset-copied-hash = ハッシュをコピーしました
asset-copied-toml = toml をコピーしました
asset-copied-id = ID をコピーしました
asset-copied-link = リンクをコピーしました
asset-origin-before = このファイルの元は
asset-origin-class-engine = （UE { $engine } で保存された { $class }）です。
asset-origin-class = （{ $class }）です。
asset-origin-engine = （UE { $engine } で保存）です。
asset-origin-end = です。
asset-origin-editor = Unreal Editor が { $date } に書き出しました。
asset-origin-editor-notes = Unreal Editor が { $date } に書き出しました（{ $notes }）。
asset-origin-hoard = Hoard が { $date } にパッケージから読み出しました。
asset-origin-hoard-notes = Hoard が { $date } にパッケージから読み出しました（{ $notes }）。
asset-origin-download = 元の .{ $ext } をダウンロード
asset-origin-discarded = 元のパッケージは変換後に破棄されました。
# An asset's history, a section near the bottom of its details: each change made to it, the latest first.
history-heading = 履歴
history-loading = 読み込み中…
history-none = ここではまだ何も変更されていません。
history-load-failed = 履歴を読み込めませんでした: { $error }
# Who made a group of changes. $who is a person's name.
history-by-ai = AI
history-by-rule = ルール
history-by-someone = だれか
history-by-app = { $who }（アプリ経由）
history-by-assistant = { $who }（アシスタント経由）
history-field-description = 説明
# One change to a tag. "Kept" is a person accepting a tag the AI or a rule suggested.
history-tag-added = タグ { $tag } を付けました
history-tag-removed = タグ { $tag } を外しました
history-tag-kept = 提案されたタグ { $tag } を残しました
history-tag-changed = タグ { $tag } を変更しました
history-unit-joined = { $unit } に { $role } として追加しました
history-unit-left = { $unit } から外しました（{ $role } でした）
history-unit-role = { $unit } 内: { $from } → { $to }
history-unit-gone = 削除されたユニット
history-reviewed = 確認済みにしました
history-unreviewed = 未確認にしました
# One change to a field. $field is its name (Name, Category, Rating…), $from and $to what it was and became.
history-set = { $field }: { $to } に設定
history-cleared = { $field }: クリア（元は { $from }）
history-changed = { $field }: { $from } → { $to }
# Beside each change, for those who can edit: puts back what it was before that change.
history-revert = 元に戻す
history-revert-title = この変更で変わった内容を元に戻します
history-reverted = 元に戻しました: { $change }
history-revert-failed = 元に戻せませんでした: { $error }
asset-details = アセットの詳細
asset-in-pack = ·
asset-previous = 前のアセット
asset-next = 次のアセット
asset-favorite = お気に入り
asset-favorite-on-title = お気に入りに追加済み（F で外す）
asset-favorite-off-title = お気に入りに追加（F）
asset-share = 共有
asset-share-title = このアセットへのリンクを共有（開いた人はまず Hoard にサインインします）
asset-layout-panel = サイドパネルに表示
asset-layout-page = ページ全体に表示
asset-layout-page-title = ページ全体に表示: 詳細の横に大きなプレビュー
asset-close = 詳細を閉じる
asset-rename-title = クリックして名前を変更
asset-name = 名前
asset-views-alt = 4 方向から見たモデル
asset-inspect-aria = { $name } を全画面で調べる
asset-inspect-title = 調べる: ズーム、タイル、チャンネル
asset-playback-position = 再生位置
asset-playback-value = { $current } / { $duration }
asset-pause = 一時停止
asset-play = 再生
asset-waveform-drawing = 波形を描画中…
asset-waveform-skipped = このサイズのファイルには波形を表示しません
asset-play-animation = アニメーションとして再生
asset-show-views = タグ付けで使った 4 方向のシートを表示
measured-heading = 計測ビュー
measured-material = 素材
measured-weight = 重さ
measured-front = 正面
measured-unknown = 不明
measured-guessed-word = 名前・タグ・マテリアルの「{ $word }」という語から推定
measured-estimated-solid = 推定: 中実 { $volume } m³ × { $density } kg/m³（{ $material }）
measured-estimated-walls = 推定: 厚さ { $wall } mm の壁 { $area } m² × { $density } kg/m³（{ $material }）、概算
measured-weight-invalid = 重さをキログラムで入力してください（例: 2.5）
measured-make-front-view = { $view }ビューを正面にする
measured-view-right = 右
measured-view-back = 背面
measured-view-left = 左
measured-material-wood = 木
measured-material-metal = 金属
measured-material-plastic = プラスチック
measured-material-glass = ガラス
measured-material-ceramic = 陶器
measured-material-stone = 石
measured-material-concrete = コンクリート
measured-material-fabric = 布
measured-material-paper = 紙
measured-material-organic = 有機物
measured-material-rubber = ゴム
measured-material-leather = 革
measured-weight-after-views = 計測ビューを描いた後に算出します
measured-front-set = ファイルの { $side } 側（手動で設定）
measured-front-file = ファイルのまま (+z)
measured-front-saved = 正面を保存しました。ビューがそれに合わせて回転します。
measured-alt = メートル単位のグリッド上で 6 方向から見たモデル: 3/4、正面、右、背面、左、上
measured-failed = このモデルの計測ビューを描けませんでした。
measured-is-front = 正面
measured-make-front = ここを正面にする
measured-piece = パーツ
measured-whole-file = ファイル全体
asset-palette = 画像の色
asset-swatch-title = { $hex }、画像の { $percent }%。この色のアセットを探す
asset-swatch-aria = { $hex } のアセットを探す（この画像の { $percent }%）
asset-more-like-this = これに似たもの
asset-desc-label = あなたの説明
asset-desc-placeholder = これは何か、どこで使うか…
asset-save = 保存
asset-cancel = キャンセル
asset-desc-family = { $count } 個のバリエーションすべてに保存します
asset-desc-edit = 説明を編集
asset-desc-write = 説明を書く
asset-desc-ai = AI が作成
asset-desc-file = ファイルから
asset-desc-store-before = 出典:
asset-desc-store-page = { $store } のページ
asset-desc-store-page-unnamed = ストアページ
asset-desc-store-after = （パック全体）
asset-less = 閉じる
asset-more = 続きを表示
asset-tags = タグ
asset-tag-add-label = タグを追加
asset-tag-add-placeholder = タグを追加（例: mood:tense）
asset-apply-family = 変更を { $count } 個のバリエーションすべてに適用
asset-tags-accept-all = 推測 { $count } 件をすべて残す
asset-tags-accept-all-title = ルールと AI が推測したタグをすべて自分のタグとして残す
# Before a list of tags someone removed, which the taggers won't put back; each can be clicked to restore it.
asset-tags-rejected = 却下済み:
asset-tag-restore-title = { $tag } を戻す
asset-tags-also-under = 上位のタグ:
# Under the tag box: tags that assets which look like this one have and it doesn't, each added with a click.
asset-tags-from-similar = 似たアセットのタグ:
asset-tag-suggest-title = { $tag } を追加
asset-details-heading = 詳細
asset-field-category = カテゴリー
asset-field-license = ライセンス
asset-field-source = ソース
asset-field-rating = 評価
# Shown in place of an empty value, to fill it in.
asset-field-add = 追加
asset-field-new = フィールドを追加
asset-field-name = フィールド名
asset-field-value = 値
# After a license the asset gets from its pack rather than its own.
asset-field-from-pack = パックから
asset-field-license-placeholder = CC0 や CC-BY 4.0 など
asset-field-remove-placeholder = 空にすると削除
# $field is a field's name, like "License".
asset-field-edit-title = { $field } を編集
asset-field-saved = { $field } を保存しました
asset-field-cleared = { $field } を消去しました
asset-rate = 星 { $count } つ
asset-rated = 星 { $count } つに評価しました
asset-rating-clear-title = もう一度クリックで評価を消去
asset-rating-cleared = 評価を消去しました
# An asset's rating: the star it has now, clicked again, takes it down to one fewer.
asset-rating-down-title =
    { $count ->
       *[other] もう一度クリックで星 { $count } つ
    }
asset-collections = コレクション
asset-collection-remove = { $name } から外す
asset-collection-add-another = 別のコレクションに追加
asset-collection-add = コレクションに追加
asset-units = ユニット
asset-unit-add = ユニットに追加
asset-unit-add-another = 別のユニットに追加
asset-unit-make = これからユニットを作成
asset-unit-remove = { $name } から外す
song-parts = パート
song-part-of = 次の曲のパート:
song-edit = パートを編集
song-ungroup = グループ解除
song-ungrouped = { $name } を別々のサウンドに戻しました
song-take-out = { $name } を曲から外す
song-taken-out = { $name } を単独に戻しました
song-made = { $name } を 1 つの曲にしました
song-change-failed = 曲を変更できませんでした: { $error }
song-maybe = この曲のパートかもしれないもの
song-maybe-with = 次と 1 つの曲かもしれません:
song-maybe-note = 名前は一致していますが、録音が同じものとははっきり聞き取れません。
song-add = 追加
song-turn-down = 除外
song-field-section = セクション
song-field-number = 番号
song-field-version = バージョン
song-field-layer = レイヤー
song-version-placeholder = 例: インストゥルメンタル
song-layer-placeholder = 例: ドラム
song-original = オリジナル
song-keep-looping = ループを続ける
song-next = 次: { $part }
song-next-title = 今のループが終わると次へ進みます
song-section-whole = 曲全体
song-section-intro = イントロ
song-section-loop = ループ
song-section-part = パート
song-section-transition = つなぎ
song-section-ending = エンディング
song-section-outro = アウトロ
song-section-stinger = スティンガー
asset-used-in = 使用先
asset-used-in-title = { $name } の内容を表示
asset-used-in-synced = { $when }に同期
asset-maps = マップ
asset-show-more = さらに { $count } 件表示
asset-materials-heading =
    { $count ->
       *[other] マテリアル
    }
asset-material-maps-aria = { $name }: マップ
asset-variants = バリエーション（{ $count } 種類）
asset-fit-animations = 合うアニメーション ({ $count })
asset-fit-characters = 合うキャラクター ({ $count })
asset-copies = 同一のコピー
asset-copies-note = 同じバイト列は 1 回だけ保存されます。これらのパックにもこのファイルが含まれています。
asset-near-copies = ほぼ同じコピー
asset-near-copies-note = サイズ、サンプルレート、形式だけが違う同じものです。最良のコピーに印が付いています。
asset-near-copies-best = サイズ、サンプルレート、形式だけが違う同じものです。これが最良のコピーです。
asset-near-best = 最良
asset-unreal-converted = Unreal から変換
asset-piece-heading = ファイルの一部
asset-piece-before = Hoard が次のファイルから切り出しました:
asset-piece-after = ({ $date })。ファイルはほかの部分とともにそのまま残ります。
asset-rule-converted = ルールで変換
# Followed by the original file's name: "A conversion rule made this GLB on 3 May 2026 from tree.obj".
asset-rule-was = { $date } に変換ルールがこの { $format } を作成しました。元のファイル:
asset-rule-kept-until = 元のファイルは { $date } まで保存されます。
asset-rule-rebuilt = FLAC には WAV の内容がすべて保持されているので、いつでも WAV を元のとおりにダウンロードしたり戻したりできます。
asset-rule-put-back = 元のファイルに戻す
asset-rule-put-back-title = { $file } を元に戻しますか？
asset-rule-put-back-body = 変換したファイルは削除され、元のファイルがタグ、コレクション、リンクを引き継いでその場所に戻ります。以後、変換ルールはこのファイルを変更しません。
asset-rule-put-back-done = { $file } を元に戻しました
asset-rule-let-go = 設定で指定された元のファイルの保存期間が過ぎたため、元のファイルは削除されました。
asset-unreal-package = Unreal パッケージから
asset-ue-needs-editor-before = Unreal Editor を待っています: { $reason }。Unreal をインストールしたマシンで
asset-ue-needs-editor-after = を実行すると、FBX として戻ってきます。
asset-ue-editor-path = UnrealEditor-Cmd へのパス
asset-ue-unsupported = パッケージのまま保持: { $reason }。
asset-ue-failed = 変換に失敗しました: { $reason }
asset-recovered = 元の .{ $ext } がこのパッケージ内に保存されていたので、Hoard が取り出しました。
asset-recovered-download = .{ $ext } をダウンロード
asset-ue-meshes-before = メッシュとアニメーションは Unreal 独自のフォーマットで保存されています。パックを変換（パックのページの「その他」）してから、Unreal Editor をインストールした環境で
asset-ue-meshes-after = を実行すると FBX が得られます。
asset-ue-registry-tags = { $count } 個のアセットレジストリタグ
asset-file = ファイル
asset-bytes = バイト数
asset-source = ソース
asset-path = パス
asset-take-of = { $file } の { $count } クリップのうちの 1 つ
asset-take-show-all = すべて表示
asset-path-open-folder = { $folder } にあるほかのものを見る
asset-download-parts = { $count } 個のパートをすべてダウンロード
asset-download-maps = { $count } 個のマップをすべてダウンロード
asset-download-linked = リンクされた { $count } 個のファイルと一緒にダウンロード
asset-download-only-title = 使っているファイルを含めず、このファイルだけ
asset-download-only = このファイルだけ
asset-include-animations = .zip にアニメーションを含める
asset-include-character = キャラクター { $name } を含める
asset-copy-toml = hoard.toml のエントリーをコピー
asset-copy-id = ID をコピー
asset-actions = その他の操作
asset-teach = このファイルを Hoard に教える
asset-teach-title = このストアのファイルを Hoard が読めるように説明します（設定 → ストアファイル）
asset-archive = アーカイブ
asset-archive-title = アーカイブから復元するか完全に削除するまで、検索に表示されなくなります

## ImageViewer.vue

image-channel-red = 赤チャンネル
image-channel-green = 緑チャンネル
image-channel-blue = 青チャンネル
image-channel-alpha = アルファチャンネル
image-channel-title = { $channel }（{ $key }）
image-bg-checker-title = 市松模様の背景（K で切り替え）
image-bg-black-title = 黒の背景（K で切り替え）
image-bg-gray-title = グレーの背景（K で切り替え）
image-bg-white-title = 白の背景（K で切り替え）
image-bg-checker = 市松模様の背景
image-bg-black = 黒の背景
image-bg-gray = グレーの背景
image-bg-white = 白の背景
image-inspect-aria = { $name } を調べる
image-preview-size = プレビュー { $width }×{ $height }、{ $bytes }
image-preview = プレビュー
image-resolution = 解像度
image-full-title = { $width }×{ $height } の元の画像を読み込みます（F）。プレビューを超えて拡大しても読み込みます
image-full-loading = フル解像度を読み込み中…
image-full-failed = フル解像度を読み込めませんでした: 再試行
image-full = フル解像度
image-zoom = ズーム
image-zoom-out-title = 縮小（−）
image-zoom-out = 縮小
image-zoom-in-title = 拡大（+）
image-zoom-in = 拡大
image-fit-title = 全体表示（0）
image-fit = 全体表示
image-actual-title = 実際のピクセル（1）
image-view = 表示
image-tile-title = 3×3 に並べて継ぎ目を確認（T）
image-tile = タイル
image-channels = チャンネル
image-close = 閉じる（Esc）
image-failed = この画像を読み込めませんでした。
image-loading = 読み込み中…
image-key-gestures = スクロールかピンチでズーム · ドラッグで移動 · ダブルクリックで拡大または全体表示
image-key-tile = タイル
image-key-background = 背景
image-key-full = フル解像度
image-key-channels = チャンネル

## SpritePlayer.vue

sprite-frame-aria = { $name }、フレーム { $frame } / { $count }
sprite-failed = これは再生できません。
sprite-loading = フレームを読み込み中…
sprite-previous = 前のフレーム
sprite-next = 次のフレーム
sprite-pause = アニメーションを一時停止
sprite-play = アニメーションを再生
sprite-animation = アニメーション
sprite-all-frames = すべてのフレーム
sprite-grid-title = シートをフレームに切り分ける方法
sprite-columns = 列
sprite-rows = 行
sprite-fps-aria = 1 秒あたりのフレーム数
sprite-fps = fps

## スプライトシートビューアー（SheetView.vue）とそのダウンロード形式（AssetDetail.vue）

# Counts under the sheet's preview, joined with " · ".
sheet-sprites =
    { $count ->
       *[other] スプライト { $count } 個
    }
sheet-pages =
    { $count ->
       *[other] { $count } ページ
    }
sheet-animations =
    { $count ->
       *[other] アニメーション { $count } 個
    }
# The box that narrows the list of sprites by name.
sheet-find = スプライトを検索
# Under the list of sprites when more match than it draws.
sheet-showing = { $total } 件中 { $shown } 件を表示
sheet-no-match = 名前にそれを含むスプライトはありません。
sheet-failed = このシートは読み込めません。
sheet-loading = シートを読み込み中…
# Under "Download as" when a sprite sheet format is picked: what the format can say, and so how the sheet comes out
# in it. Sprites are turned to fit more on a page only in formats that can say so.
sheet-note-hoard = Hoard 独自の形式です。ページはそのままで、スプライトは任意の向きに回転・トリミングされ、アニメーションと各フレームの時間も含まれます。
sheet-note-texturepacker = スプライトは時計回りに回転・トリミングされ、アニメーションは名前付きで、PixiJS や Phaser が読める形になります。
sheet-note-clockwise = スプライトは時計回りに回転・トリミングされます。アニメーションは保持できないため、フレームは番号付きの名前で並びます。
sheet-note-libgdx = スプライトは反時計回りに回転・トリミングされます。アニメーションは保持できないため、フレームは番号付きの名前で並びます。
sheet-note-godot-frames = スプライトは回転されず、トリミングした分は余白として残り、アニメーションと各フレームの時間も含まれます。
sheet-note-godot-tileset = タイルは回転もトリミングもされず、タイルサイズのグリッドに並びます。画像がすでにグリッドになっている場合はそのまま使います。
sheet-note-grid = すべてのスプライトを正立させ、キャンバス全体のまま同じサイズのセルに並べます。シートをグリッドで切り分けるツールならどれでも読めます。
sheet-note-frames = すべてのスプライトを正立させ、キャンバス全体のまま、それぞれの名前を付けた PNG にします。

## TextViewer.vue、TextPreview.vue、text.ts

text-lang-config = 設定ファイル
text-lang-table = 表
text-lang-code = コード
text-lang-script = スクリプト
text-lang-text = テキスト
text-copy-blocked = コピーできませんでした: ブラウザーにブロックされました
text-read-aria = { $name } を読む
text-lines = { $count } 行
text-show-as = 表示形式
text-tree-title = 折りたためるツリー（T）
text-tree = ツリー
text-pretty-title = インデントを整形（P）
text-pretty = 整形
text-raw-title = 書かれたまま（R）
text-raw = 未加工
text-document-title = ドキュメントとして（D）
text-document = ドキュメント
text-source-title = 書かれたままの Markdown（R）
text-source = ソース
text-page-title = ブラウザーがフォルダーから開いたときの表示。Hoard からは切り離されています (P)
text-page = ページ
text-page-source-title = 書かれたままのページ (R)
text-page-aria = { $name } のページ表示
text-page-error = このページを開けませんでした: { $error }
text-fold = 折りたたむ
text-expand-all-title = すべて展開
text-expand-all = すべて展開
text-collapse-all-title = すべて折りたたむ
text-collapse-all = すべて折りたたむ
text-group-text = テキスト
text-wrap-title = 長い行を折り返す（W）
text-wrap = 折り返し
text-copy-title = テキストをコピー（C）
text-copied = コピーしました
text-copy = コピー
text-download-title = ファイルをダウンロード
text-download = ダウンロード
text-close = 閉じる（Esc）
text-truncated = { $total } のうち最初の { $shown } を表示しています。
text-truncated-json = { $total } のうち最初の { $shown } を表示しています（ツリーにはファイル全体が必要です）。
text-show-all = すべて表示
text-json-error = この JSON は解析できません: { $error }
text-contents-aria = { $name } の内容
text-loading = 読み込み中…
text-load-error = このファイルを読み込めませんでした: { $error }
text-binary = このファイルはテキストではなくバイナリなので、ここで読めるものはありません。ダウンロードして専用のツールで開いてください。
text-key-tree = ツリー
text-key-pretty = 整形
text-key-raw = 未加工
text-key-document = ドキュメント
text-key-source = ソース
text-key-page = ページ
text-key-wrap = 折り返し
text-key-copy = コピー
text-key-find = 検索
text-key-close = 閉じる
text-preview-aria = { $name } を全画面で読む
text-preview-read = 読む

## JsonTree.vue、JsonPicker.vue

json-items = { $count } 個の項目
json-keys = { $count } 個のキー
json-fold = 折りたたむ
json-unfold = 展開
json-unfold-summary = { $summary }を展開
json-show-more = さらに { $count } 件表示
json-left = （残り { $count } 件）
json-picker-more = … ほか { $count } 件

## 3D モデルビューアー

model-viewer-failed = 3D ビューアーを読み込めませんでした（{ $error }）。ページを再読み込みすると直ることがあります
model-loading-viewer = 3D ビューアーを読み込み中…
model-loading = モデルを読み込み中…
model-show-failed = このモデルを表示できませんでした: { $error }
model-preview-failed = このモデルをプレビューできませんでした: { $error }
model-error-converting = サーバーがまだこのモデルを変換中です
model-error-converting-desktop = Hoard がまだこのモデルを変換中です
model-error-no-loader = .{ $ext } を読み込めるブラウザー用ローダーがありません
model-dialog = { $name } を 3D で表示
model-title-stats = { $triangles } 三角形 · { $meshes } メッシュ · { $materials } マテリアル
model-triangles = { $count } 三角形
model-group-camera = カメラ
model-group-shading = シェーディング
model-group-background = 背景
model-group-animation = アニメーション
model-group-view = 表示
model-group-show = 表示する項目
model-frame-title = モデルを画面に収める（F）
model-frame = 収める
model-reset-title = 最初の視点に戻る（R）
model-reset = リセット
model-turn-title = ゆっくり回転（A）
model-turn = 回転
model-textures-title = テクスチャ（T）
model-textures = テクスチャ
model-full-res-title = フル解像度のテクスチャ（H）: 各テクスチャファイルをサイズにかかわらずそのまま使います。オフのときは最大 2048 px の軽量プレビューを使います
model-full-res = フル解像度
model-light-title = 環境光（E）
model-light = ライト
model-grid-title = 床のグリッド（G）
model-grid = グリッド
model-bg-checker = 市松模様の背景
model-bg-dark = 暗い背景
model-bg-gray = グレーの背景
model-bg-light = 明るい背景
model-bg-env = 環境の背景
model-bg-title = { $background }（K で切り替え）
model-pause-title = 一時停止（Space）
model-play-title = 再生（Space）
model-pause = 一時停止
model-play = 再生
model-animation-clip = アニメーションクリップ
model-animation = アニメーション
model-plays-on = 再生するキャラクター
model-plays-everywhere = どこでも使う
model-plays-everywhere-title = このスケルトンのアニメーションを、サムネイルも含めてすべて { $name } で再生します
model-plays-everywhere-done = このスケルトンのアニメーションは { $name } で再生されるようになりました。サムネイルを描き直しています。
model-plays-everywhere-failed = 再生するキャラクターを変更できませんでした: { $error }
model-rest-pose = レストポーズ
model-close-title = 閉じる（Esc）
model-full-screen = 全画面
model-open-full-screen = 全画面の 3D ビューアーを開く
model-menu-fold = メニューを折りたたむ
model-menu-show = メニューを表示
model-view-prefix = 表示:{ " " }
model-menu-render = レンダー
model-menu-maps = マップ
model-menu-inspect = 調査
model-mode-final = 最終レンダー
model-mode-raw = 素のレンダー
model-mode-color = ベースカラー
model-mode-roughness = ラフネス
model-mode-metalness = メタルネス
model-mode-normal = 法線
model-mode-ao = オクルージョン
model-mode-matcap = Matcap
model-mode-uv = UV チェッカー
model-mode-geometry = ジオメトリ
model-mode-title = { $mode }（{ $key }）
model-wireframe-title = ワイヤーフレーム（W）、どの表示にも重ねられます
model-wireframe = ワイヤーフレーム
model-info-title = シーン情報（I）
model-info = シーン情報
model-info-close = シーン情報を閉じる
model-info-close-title = 閉じる（I）
model-info-geometries = ジオメトリ
model-info-materials = マテリアル
model-info-textures = テクスチャ
model-info-triangles = 三角形
model-info-vertices = 頂点
model-info-units = 単位
model-info-in-meters = ファイルが示す単位から、メートルで表示しています
model-units-m = メートル
model-units-cm = センチメートル
model-units-mm = ミリメートル
model-units-in = インチ
model-units-ft = フィート
model-units-other = 1 単位 = { NUMBER($n, maximumSignificantDigits: 3) } m
model-units-unknown = 記載なし
model-info-no-units = このフォーマットは単位を示していません
model-info-height = 高さ
model-info-length = 長さ
model-info-width = 幅
model-length-units = { NUMBER($n, maximumSignificantDigits: 3) } 単位
model-length-m = { NUMBER($n, maximumSignificantDigits: 3) } m
model-length-cm = { NUMBER($n, maximumSignificantDigits: 3) } cm
model-length-mm = { NUMBER($n, maximumSignificantDigits: 3) } mm
model-missing-one = テクスチャが見つかりません: { $name }
model-missing-some = { $count } 個のテクスチャが見つかりません: { $names }
model-missing-more = { $count } 個のテクスチャが見つかりません: { $names }…
model-missing-count = { $count } 個のテクスチャが見つかりません
model-guessed = ファイルがテクスチャを指定していないため、名前で照合しました。
model-group-facing = 向き
model-facing-turn = 90° 回転
model-facing-turn-title = 上から見て反時計回りにモデルを 90° 回転
model-facing-tip = 90° 倒す
model-facing-tip-title = モデルの上部を前方へ 90° 倒し、寝ているモデルを立たせる
model-facing-save = このパックに適用
model-facing-save-title = { $pack } のすべてのモデルをこの向きにします。サムネイルは描き直されます。ダウンロードは作成時のままです。
model-facing-undo = 元に戻す
model-facing-undo-title = パックのモデルの元の向きに戻す
model-facing-saved = { $pack } のすべてのモデルがこの向きになりました。サムネイルを描き直しています。
model-facing-failed = パックのモデルを回転できませんでした: { $error }
model-keys-mouse = ドラッグで回転 · 右ドラッグで移動 · スクロールでズーム · ダブルクリックで画面に収める
model-key-frame = 収める
model-key-reset = リセット
model-key-view = 表示
model-key-wireframe = ワイヤーフレーム
model-key-info = シーン情報
model-key-textures = テクスチャ
model-key-full-res = フル解像度のテクスチャ
model-key-light = ライト
model-key-grid = グリッド
model-key-background = 背景
model-key-play = 再生
explorer-dialog = メッシュエクスプローラー：この結果のモデルの間を飛び回る
explorer-title = メッシュエクスプローラー
explorer-group-view = 表示
explorer-true-size = 実寸
explorer-true-size-title = 各モデルをマス目に合わせず、メートル単位の実寸（最大 24 m）で表示する（T）
explorer-animate = アニメーション
explorer-animate-title = アニメーション付きモデルの最初のクリップを再生する（Space）
explorer-orbit = 周回
explorer-orbit-title = ドラッグで見回す代わりに、選択したモデルの周りを回る（O）
explorer-open = 開く
explorer-open-title = このモデルの詳細を開く（Enter）
explorer-size = { $x } × { $y } × { $z } m
explorer-far = 遠景コピー: { $total } 三角形中 { $triangles }、{ $ms } ms で簡略化
explorer-full = 完全な詳細を読み込む
explorer-full-title = 遠景コピーの代わりにモデル全体を読み込みます。大きなモデルは時間がかかり、メモリーも多く使います。
explorer-full-loading = 完全な詳細を読み込み中…
explorer-empty = この結果には 3D で表示できるものがありません。
explorer-hud-loaded = { $total } 件中 { $loaded } 件のモデルを読み込み済み
explorer-hud-loading = { $count } 件を読み込み中
explorer-hud-far = 遠景コピー: { $count } 件、各 ~{ $ms } ms
explorer-hud-far-title = 詳細なモデルは、サーバーが作る簡略なコピーから描かれます。時間は、サーバーがそれぞれの簡略化にかかった平均です。
explorer-hud-memory = ~{ $mb } MB
explorer-hud-speed = 速度 { $speed } m/s
explorer-hud-fps = { $fps } fps
explorer-keys-mouse = クリックで選択 · ドラッグで見回す · 中ボタンドラッグで移動 · Alt+ドラッグで周回 · スクロールで前後に移動、右ボタンを押しながらで速度を変更 · ダブルクリックで画面に収める · 左＋右ボタンを押してドラッグで平行移動
explorer-key-fly = 飛行
explorer-key-down-up = 下降、上昇
explorer-key-faster = 速く
explorer-key-open = 開く
explorer-key-true-size = 実寸
explorer-key-orbit = 周回
explorer-key-animate = アニメーション
explorer-key-close = 閉じる

## マテリアル

material-role-base-color = カラー
material-role-normal = 法線
material-role-normal-dx = 法線（DirectX）
material-role-roughness = ラフネス
material-role-gloss = グロス
material-role-metalness = メタルネス
material-role-ao = アンビエントオクルージョン
material-role-orm = オクルージョン、ラフネス、メタル
material-role-mra = メタル、ラフネス、オクルージョン
material-role-rma = ラフネス、メタル、オクルージョン
material-role-height = ハイト
material-role-bump = バンプ
material-role-cavity = キャビティ
material-role-specular = スペキュラー
material-role-opacity = 不透明度
material-role-emissive = エミッシブ
material-role-translucency = 半透明
material-role-base-color-name = カラー
material-role-normal-name = 法線
material-role-normal-dx-name = 法線（DirectX）
material-role-roughness-name = ラフネス
material-role-gloss-name = グロス
material-role-metalness-name = メタルネス
material-role-ao-name = アンビエントオクルージョン
material-role-orm-name = オクルージョン・ラフネス・メタル
material-role-mra-name = メタル・ラフネス・オクルージョン
material-role-rma-name = ラフネス・メタル・オクルージョン
material-role-height-name = ハイト
material-role-bump-name = バンプ
material-role-cavity-name = キャビティ
material-role-specular-name = スペキュラー
material-role-opacity-name = 不透明度
material-role-emissive-name = エミッシブ
material-role-translucency-name = 半透明
material-maps = { $count } 個のマップ
material-dialog = マテリアル { $name } を表示
material-up-to = 最大 { $size }
material-repeat-size = 1 リピート { $size }
material-shape-sphere = 球
material-shape-cube = 立方体
material-shape-plane = 平面
material-shape-title = { $shape }（{ $key }）
material-group-shape = 形状
material-group-tiling = タイリング
material-real-title = 実寸: 1 リピートは { $size }、球の直径は 2 m（T で切り替え）
material-repeat-title = { $n } 回リピート（T で切り替え）
material-real = 実寸
material-repeat = { $n }×
material-height-title = ハイトマップで表面をどれだけ押し出すか
material-height = ハイト
material-height-strength = ハイトの強さ
material-loading = マテリアルを読み込み中…
material-show-failed = このマテリアルを表示できませんでした: { $error }
material-preview-failed = このマテリアルをプレビューできませんでした: { $error }
material-group-maps = マップ
material-map-show = { $map } マップを表示
material-map-hide = { $map } マップを隠す
material-map-unused = プレビューでは使用されません
material-open-full-screen = 全画面のマテリアルビューアーを開く
material-keys-mouse = ドラッグで回転 · 右ドラッグで移動 · スクロールでズーム · マップをクリックでオフ
material-key-shape = 形状
material-key-tiling = タイリング
material-key-turn = 回転

## theme.ts

theme-slate = Slate
theme-paper = Paper
theme-linen = Linen
theme-sage = Sage
theme-lilac = Lilac
theme-blush = Blush
theme-graphite = Graphite
theme-obsidian = Obsidian
theme-ember = Ember
theme-moss = Moss
theme-aubergine = Aubergine
theme-oxblood = Oxblood
theme-sky = Sky
theme-mint = Mint
theme-apricot = Apricot
theme-lemon = Lemon
theme-midnight = Midnight
theme-lagoon = Lagoon
theme-neon = Neon
theme-light-slate-blurb = 涼しげな青みがかったグレー
theme-light-paper-blurb = 素朴なニュートラルグレー
theme-light-linen-blurb = 温かみのあるクリームとアンバー
theme-light-sage-blurb = 柔らかな緑
theme-light-lilac-blurb = 淡いすみれ色
theme-light-blush-blurb = くすんだローズ
theme-light-sky-blurb = 澄んだ空色
theme-light-mint-blurb = 涼しげなアクアミント
theme-light-apricot-blurb = やわらかなピーチとオレンジ
theme-light-lemon-blurb = 淡い黄色とオーカー
theme-dark-graphite-blurb = 色味のないニュートラルグレー
theme-dark-slate-blurb = 青みがかったグレー
theme-dark-obsidian-blurb = 黒に近い色、OLED 向け
theme-dark-ember-blurb = 温かみのあるチャコールとアンバー
theme-dark-moss-blurb = 森のような緑がかった黒
theme-dark-aubergine-blurb = プラムがかった黒とライラック
theme-dark-oxblood-blurb = ワインがかった黒とコーラル
theme-dark-midnight-blurb = 深いネイビーと空色
theme-dark-lagoon-blurb = 深いティールとアクア
theme-dark-neon-blurb = 黒に近い色とビビッドピンク

## texnames.ts

texnames-needs-map = パターンには { "{" }map{ "}" } が必要です。ないと、マテリアルのすべてのマップが同じ名前になります
texnames-placeholders = パターンには { "{" }name{ "}" }、{ "{" }map{ "}" }、{ "{" }size{ "}" } を使えます
texnames-bad-characters = 名前に < > : " / \ | ? * は使えません
texnames-no-suffix = { $role } マップにサフィックスを指定してください
texnames-bad-suffix = { $role } マップのサフィックスに < > : " / \ | ? * は使えません
texnames-slot-no-suffix = 「{ $slot }」にサフィックスを指定してください
texnames-slot-bad-suffix = 「{ $slot }」のサフィックスに < > : " / \ | ? * は使えません
texnames-ending-missing = 独自の末尾にはそれぞれ、探す末尾を指定してください
texnames-ending-bad = 独自の末尾に < > : " / \ | ? * は使えません
texnames-ending-twice = { $ending } が独自の末尾に 2 回含まれています
texnames-slot-metallic-roughness = メタルとラフネス
texnames-slot-specular-color = スペキュラーカラー
texnames-slot-specular-glossiness = スペキュラーとグロシネス
texnames-slot-clearcoat = クリアコート
texnames-slot-clearcoat-roughness = クリアコートのラフネス
texnames-slot-clearcoat-normal = クリアコートの法線
texnames-slot-sheen-color = シーンカラー
texnames-slot-sheen-roughness = シーンのラフネス
texnames-slot-transmission = トランスミッション
texnames-slot-thickness = 厚み
texnames-slot-diffuse-transmission = 拡散透過
texnames-slot-diffuse-transmission-color = 拡散透過カラー
texnames-slot-iridescence = イリデセンス
texnames-slot-iridescence-thickness = イリデセンスの厚み
texnames-slot-anisotropy = 異方性

## storeFormats.ts

storefiles-field-title = タイトル
storefiles-field-title-hint = 掲載ページの正確なタイトルです。パックの名前になり、これがないとファイルはスキップされます。
storefiles-field-seller = 販売者
storefiles-field-seller-hint = 作った人、または販売している人です。
storefiles-field-license = ライセンス
storefiles-field-license-hint = ファイルに書かれているとおり（例: CC-BY-4.0）。
storefiles-field-url = ストアページ
storefiles-field-url-hint = 掲載ページのアドレスで、http:// または https:// で始まります。
storefiles-field-words = タグ
storefiles-field-words-hint = タグとして付ける語句です。カンマ区切りの値は分割されます。
storefiles-field-type = 種類
storefiles-field-type-hint = 「3D model」や「surface」のような、それが何かを示すものです。タグにもなります。
storefiles-field-colors = 色
storefiles-field-colors-hint = その色で、color: タグになります。
storefiles-field-id = ストア ID
storefiles-field-id-hint = ストアでの ID です。英字、数字、_、- を使えます。
storefiles-field-origin = 制作地
storefiles-field-origin-hint = 制作またはスキャンした場所で、説明に使います。
storefiles-field-size = サイズ
storefiles-field-size-hint = 大きさを言葉で表したもので、説明に使います。
storefiles-field-title-name = タイトル
storefiles-field-seller-name = 販売者
storefiles-field-license-name = ライセンス
storefiles-field-url-name = ストアページ
storefiles-field-words-name = タグ
storefiles-field-type-name = 種類
storefiles-field-colors-name = 色
storefiles-field-id-name = ストア ID
storefiles-field-origin-name = 制作地
storefiles-field-size-name = サイズ

## StoreFormatsPanel.vue

storefiles-load-failed = ストアファイルのフォーマットを読み込めませんでした: { $error }
storefiles-remove-title = { $name } を削除しますか？
storefiles-remove-body = { $file } をデータフォルダーから削除します。これで読み取り済みのパックは、読み取った内容をそのまま保持します。
storefiles-remove = 削除
storefiles-removed = { $name } を削除しました。
storefiles-remove-failed = { $name } を削除できませんでした: { $error }
storefiles-unread = Hoard が読まないファイル
storefiles-loading = 読み込み中…
storefiles-unread-none = ありません。ライブラリに、未対応のストアのファイルらしきものはありません。
storefiles-unread-what = 複数のパックにある、またはストアのファイルらしい名前で、どのフォーマットも読まないファイルです。
storefiles-unread-packs = { $count } 個のパック
storefiles-unread-example = 例: { $pack }
storefiles-teach = このファイルを Hoard に教える
storefiles-formats = フォーマット
storefiles-formats-what = 自分のフォーマットが先に試され、同じ名前の組み込みフォーマットの代わりになります。
storefiles-dir-before = 保存先:
storefiles-dir-after = { "" }
storefiles-yours = 自分用
storefiles-built-in = 組み込み
storefiles-edit = 編集
storefiles-start-from = これをもとに作成

## TagsPanel.vue

tags-load-failed = タグを読み込めませんでした: { $error }
tags-rename-title = { $tag } の名前を変更しますか？
tags-merge-title = { $count } 個のタグを統合しますか？
tags-rename-body = その { $count } 件のアセットには代わりに { $into } が付き、今後タグ付けでは新しい名前が使われます。
tags-merge-body = 最大 { $count } 件のアセットで、{ $tags } が { $into } になります。今後タグ付けでは { $into } が使われます。
tags-rename = 名前を変更
tags-merge = 統合
tags-merged = { $count } 件のアセットに { $into } が付きました
tags-merge-failed = 統合できませんでした: { $error }
tags-forget-failed = 変更できませんでした: { $error }
tags-find = タグを探す
tags-find-placeholder = タグを探す（例: rock、set:）
tags-sort = 並び順
tags-sort-count = 使用数順
tags-sort-name = 名前順
tags-count = { $count } 個のタグ
tags-count-more = { $count } 個以上のタグ
tags-what = 同じ意味のタグを選んで統合するか、1 つ選んで名前を変更してください。
tags-new-name = 新しい名前
tags-merge-into = 統合先
tags-saved-as-before = 保存名:
tags-saved-as-after = { "" }
tags-cancel = キャンセル
tags-loading = 読み込み中…
tags-none = タグはありません。
tags-none-containing = 「{ $text }」を含むタグはありません。
tags-browse-title = { $tag } が付いたアセットを閲覧
tags-browse = 閲覧
tags-merged-heading = 統合したタグ
tags-merged-what = タグ付けでこれらの古い名前が出てきたときは、統合先のタグがアセットに付きます。
tags-allow-old = 古い名前を再び許可
tags-lookalike-heading = 似ているタグ
tags-lookalike-what = 複数形、同じ語の続け書き、1 文字違い、または名前空間付きのタグとしても存在する語（red と color:red）など。統合すると使用数の多い名前か名前空間付きの名前が残り、以降はタグ付けでその名前が使われます。
tags-lookalike-merge-title = { $other } を { $keep } に統合
tags-lookalike-apart = 別のタグ
tags-lookalike-apart-title = { $a } と { $b } は意味が違います：統合の提案をやめる
tag-page-alias-remove = 旧名 { $alias } を忘れる：タグ付けで { $tag } の代わりに再び付くことがあります
# A tag's own page, above the results while that one tag is browsed. How many assets have it.
tag-page-count = { $count } 件のアセット
# Old names merged into the tag ($names, separated by commas).
tag-page-aliases =
    { $count ->
       *[other] 旧名: { $names }
    }
tag-page-aliases-label =
    { $count ->
       *[other] 旧名:
    }
# Browsing a tag that was merged into another.
tag-page-merged = { $tag } は { $into } に統合されました。
tag-page-show = { $tag } を表示
# Shown to people who edit when the tag says nothing yet; clicking it lets them write what it means.
tag-page-describe = このタグの意味を書く…
tag-page-describe-label = このタグの意味
tag-page-describe-placeholder = 何のためのタグか、何が当てはまるか。Enter で保存。
tag-page-describe-edit = クリックして変更
tag-page-description-saved = タグの意味を保存しました
# The tag's picture: one of its assets stands for it.
tag-page-picture = このタグの画像を選ぶ
tag-page-picture-help = このタグのアセットから 1 つ選んで代表にします
tag-page-picture-nothing = 表示中のアセットに画像のあるものはありません。
tag-page-picture-none = 画像なし
tag-page-picture-saved = 画像を設定しました
tag-page-picture-removed = 画像を外しました
tag-page-rename = 名前を変更…
tag-page-rename-title = 新しい名前、または統合先にする別のタグの名前を入力してください
tag-page-rename-label = 新しい名前
tag-page-save-failed = タグを保存できませんでした: { $error }
# Above a tag's name on its page: the broader tags it goes under, each a link.
tag-page-under = 上位タグ
tag-page-parent-add = 上位タグに入れる…
tag-page-parent-add-title = このタグを広い意味のタグの下に入れます。そのタグを検索すると、これらも見つかります
tag-page-parent-placeholder = 上位のタグ（例: 乗り物）
# The × beside a broader tag on a tag's page.
tag-page-parent-remove = { $tag } を { $parent } の下から外す
tag-page-parent-saved = { $tag } を { $parent } の下に入れました
tag-page-parent-removed = { $tag } を { $parent } の下から外しました
# Before the narrower tags on a tag's page, each a link with how many assets have it.
tag-page-narrower = 下位タグ:
tag-page-narrower-title = { $tag } を検索すると、これらも見つかります
# Settings → Tags: the tags put under broader ones, as a tree.
tags-tree-heading = 上位と下位
tags-tree-what = ここかタグのページで、タグを上位のタグの下に入れられます。上位のタグを検索すると、その下にあるものもすべて見つかります。
tags-tree-none = まだ何も入れ子になっていません。「車」を「乗り物」の下に入れてみましょう。
tags-tree-tag-label = 上位タグの下に入れるタグ
tags-tree-tag-placeholder = タグ（例: 車）
tags-tree-goes-under = を次の下に:
tags-tree-parent-label = 上位のタグ
tags-tree-put = 下に入れる

## LibraryStats.vue

stats-source-human = 人が追加
stats-source-ai = AI の提案
stats-source-rule = 組み込みのルール
stats-source-meta = ファイルから
stats-assets = アセット
stats-packs = パック
stats-on-disk = ディスク使用量
stats-duplicates-title = { $count } 個のファイルは他のファイルとバイト単位で同一のコピーで、1 回だけ保存されています
stats-saved-dedup = 重複排除で節約
stats-distinct-tags = タグの種類
stats-archive = アーカイブ内
stats-load-failed = 詳細を読み込めませんでした: { $error }
stats-counting = 集計中…
stats-as-of = { $time } 時点
stats-updating = 更新中…
stats-by-kind = 種類別の容量
stats-files-size = { $name }: { $count } 個のファイル、{ $size }
stats-months = この 1 年間に追加
stats-month = { $month }: { $count } 件のアセット、{ $size }
stats-tagging = タグ付け
stats-tagged = タグあり
stats-untagged = { $count } 件はタグなし
stats-described = 説明あり
stats-described-assets = { $count } 件のアセット
stats-human-edited = 手作業で編集
stats-human-edited-unit =
    { $count ->
       *[other] 件のアセット
    }
stats-source-different = { $count } 種類
stats-most-used = よく使われるタグ
stats-show-tag = { $tag } のアセットを表示
stats-file-types = ファイルの種類
stats-biggest-packs = 大きいパック
stats-browse-pack = { $name } を閲覧
stats-largest-files = 大きいファイル
stats-open-file = { $name } を開く
stats-empty = ライブラリにはまだ何もありません。パックを追加すると、ここに数字が表示されます。

## HoardPanel.vue

hoard-title = あなたの宝の山
hoard-what = ライブラリのアセットはそれぞれ宝物ひとつで、種類によってどの宝物かが決まります。新しいものを集めると、あなたの山に加わります。
hoard-sign-in = サインインすると、自分だけの宝の山を集められます。
hoard-new = 集められる新しい戦利品: { $count }
hoard-none-new = 新しく集めるものはありません。
hoard-collect = 集める
hoard-unavailable = このブラウザーでは宝の山を描画できません: { $error }
hoard-collect-failed = 集めたものを記録できませんでした: { $error }
hoard-arcade = アーケード画面
hoard-full-screen = 全画面表示
hoard-leave-full-screen = 全画面表示を終了
hoard-label = 宝の山を守るドラゴン。宝物: { $count }
hoard-gold = 金貨
hoard-gems = 宝石
hoard-books = 本
hoard-weapons = 武器
hoard-bones = 骨
hoard-tablets = ルーン石板
hoard-paintings = 絵画
hoard-potions = 薬瓶

## UpdatesPanel.vue

updates-saved = 更新の準備ができたら Hoard がこのアドレスを呼び出します
updates-saved-none = 呼び出すアドレスはありません
updates-save-failed = 保存できませんでした
updates-call-answered = 応答: { $result }
updates-call-refused = リクエストを受け付けませんでした: { $result }
updates-call-failed = 呼び出せませんでした
updates-called = { $when } に { $version } のために呼び出しました: { $result }
updates-called-failed = { $when } に { $version } のために呼び出しました: { $result }。Hoard は 1 時間後にもう一度試します。
updates-latest = Hoard { $version } が最新リリースです。
updates-out = Hoard { $version } がリリースされました。
updates-out-idle = Hoard { $version } がリリースされました。何も処理していない間に、数分以内に呼び出します。
updates-out-busy = Hoard { $version } がリリースされました。処理が何もなくなるまで待っています（{ $work }）。
updates-busy-more = ほか { $count } 件
updates-busy-jobs = { $count } 件のジョブが待機中
updates-busy-uploads = { $count } 件のアップロード
updates-list-separator = 、
updates-what = 新しいリリースが出たとき、Hoard は処理が何もない状態（アップロード、ジョブ、変換、メンテナンスがない状態）になってからアドレスを呼び出せます。これで、コンテナーを更新する仕組みがアップロードの途中で再起動することはありません。リリースを JSON 本文に入れた POST を送ります。上のリリース確認が必要です。
updates-url = 呼び出すアドレス
updates-url-placeholder = なし（例: http://watchtower:8080/v1/update?container=hoard&async=true）
updates-auth = Authorization
updates-auth-saved = 保存済み（入力すると置き換え）
updates-auth-placeholder = なし（例: Bearer my-token）
updates-remove = 削除
updates-save = 保存
updates-call-now-title = 接続先の処理が実行されます
updates-call-now = 今すぐ呼び出す
updates-what-calls = 何を呼び出せますか？
updates-watchtower = Watchtower の HTTP API
updates-watchtower-at = :{ " " }
updates-watchtower-with = 、{ " " }
updates-watchtower-token = { " " }と{ " " }
updates-watchtower-its = { " " }のトークンを使います（{ " " }
updates-watchtower-endpoint = { " " }エンドポイントを有効にしておきます）。
updates-portainer = Portainer の Webhook
updates-portainer-rest = : Hoard のスタックまたはコンテナーに設定し、Re-pull image をオンにします。トークンは URL に含まれます。
updates-script = ホスト上のスクリプト
updates-script-listener = : Webhook リスナー（{ " " }
updates-script-runs = { " " }など）の背後で{ " " }
updates-script-end = { " " }を実行します。
updates-others = Home Assistant、n8n
updates-others-rest = { " " }など、Webhook を受け付けるものなら何でも使えます。
updates-poll-before = アドレスを使わない方法もあります。アクセストークンを持つスクリプトが{ " " }
updates-poll-until = { " " }を、{ " " }
updates-poll-and = { " " }が設定されて{ " " }
updates-poll-after = { " " }が true になるまでポーリングし、その後 Hoard を pull して再起動できます。

## MaintenancePanel.vue

maintenance-load-failed = メンテナンスを読み込めませんでした
maintenance-reanalyze-title = すべてのパックを再解析しますか？
maintenance-reanalyze-body = すべてのファイルを読み直すため、大きなライブラリでは長い時間がかかることがあります。順番が来るまで、パックは処理中と表示されます。自分で付けた名前、タグ、メモは残ります。
maintenance-reanalyze-confirm = 再解析
maintenance-gc-title = 未使用のファイルを削除しますか？
maintenance-gc-body = ライブラリのどこからも参照されていない保存ファイルを完全に削除します。アーカイブ内のパックのファイルは残ります。
maintenance-gc-confirm = 削除する
maintenance-start-failed = 「{ $task }」を開始できませんでした
maintenance-just-now = たった今
maintenance-minutes-ago = { $count } 分前
maintenance-hours-ago = { $count } 時間前
maintenance-took-seconds = { $count } 秒
maintenance-took-minutes = { $count } 分
maintenance-took-hours = { $hours } 時間
maintenance-loading = 読み込み中…
maintenance-running = 実行中…
maintenance-starting = 開始中…
maintenance-run = 実行
maintenance-stop = 停止
maintenance-stopping = 停止しています…
maintenance-stop-failed = 「{ $task }」を停止できませんでした
maintenance-started = { $detail } · { $when }に開始
maintenance-starting-detail = 開始中
maintenance-finished = 完了:{ " " }
maintenance-failed = 失敗:{ " " }
maintenance-never-run = 未実行
maintenance-history = 過去の実行
maintenance-col-task = タスク
maintenance-col-finished = 完了日時
maintenance-col-took = 所要時間
maintenance-col-result = 結果
maintenance-script-before = バックアップと破損チェックはスクリプトからも実行できます:{ " " }
maintenance-script-comma = 、
maintenance-script-and = 、
maintenance-script-after = 。それらの実行もここに表示されます。

## SettingsPage.vue

settings-title = 設定
settings-loading = 読み込み中…
settings-find = 設定を探す
settings-find-none = 「{ $query }」に一致する設定はありません。
settings-load-failed = 設定を読み込めませんでした: { $error }
settings-page-appearance = 外観
settings-page-appearance-blurb = 言語、テーマ、文字の大きさと余白、タイルと上部バーに表示するもの。このブラウザーにだけ保存されます。
settings-page-dragon = ドラゴン
settings-page-dragon-blurb = あなたのドラゴンの宝の山。ライブラリのアセットひとつひとつがその宝です。
settings-page-library = ライブラリ
settings-page-library-blurb = Hoard に入っているもの: 大きさ、内訳、増え方、タグ付けの状況です。アーカイブしたものは数えません。
settings-page-copies = ほぼ同じコピー
settings-page-copies-blurb = サイズ、サンプルレート、形式だけが違う同じ画像・サウンド・モデルのファイル。容量を多く使っているものから順に表示します。各セットの最良のものに印が付きます。何も削除しません。
copies-loading = ほぼ同じコピーを探しています…
copies-refreshing = 見つけた後にライブラリが変更されました。もう一度探しています…
copies-none = ほぼ同じコピーはありません。どの画像・サウンド・モデルも 1 つだけです。
copies-load-failed = ほぼ同じコピーを一覧できませんでした: { $error }
copies-sum = ほぼ同じコピーのセット: { $count }。最良でないコピーが { $size } を使っています。
copies-set = セット { $n }
copies-set-wasted = 最良でないコピーに { $size }
copies-more = さらに表示 (残り { $count })
settings-page-tags = タグ
settings-page-tags-blurb = ライブラリのすべてのタグです。同じ意味のものを統合したり、名前を変更したりできます。以後、タグ付けでは新しい名前が使われます。
settings-page-store-files = ストアファイル
settings-page-store-files-blurb = ストアがアートの横に置くファイルで、Hoard はこれを読んでパックに名前を付け、作者をクレジットします。知らないファイルを教えたり、教えた内容を共有したりできます。
settings-page-locations = ライブラリの保存場所
settings-page-locations-blurb = ライブラリを置くサーバー上のフォルダーです。Hoard がファイルを保管するフォルダーと、その場でインデックスするパックのフォルダーがあります。
settings-page-locations-blurb-desktop = ライブラリを置くフォルダーです。Hoard がファイルを保管するフォルダーと、その場でインデックスするパックのフォルダーがあります。
settings-page-tools = ツール
settings-page-tools-blurb = Hoard がファイルの変換と読み取りに使う外部プログラムです。
settings-page-ai = AI タグ付け
settings-page-ai-blurb = 組み込みのルールに加えて、AI モデルが新しいパックに名前、説明、タグを付けます。そのタグは提案として示されます。
settings-page-search-blurb = 画像を名前だけでなく写っている内容で、サウンドを聞こえ方で検索し、色だけでなく種類の似たものを見つけます。
settings-page-search-tab = 検索
settings-page-adding = パックの追加
settings-page-adding-blurb = パックが追加されたとき、読み取りとタグ付けのほかに Hoard が行うことです。
settings-page-downloads = ダウンロード
settings-page-downloads-blurb = Hoard が送るもの（ダウンロード、zip、hoard ツール、AI アシスタント）でのファイルの名前の付け方です。ライブラリ内のファイルはそのままです。
settings-page-account = アカウント
settings-page-account-blurb = あなたのパスワード、サインインできる他のユーザー、スクリプトや他のプログラム用のアクセストークンです。
settings-page-auth = 認証
settings-page-auth-blurb = サインインの方法です。Hoard 独自のアカウント、LDAP ディレクトリ、Microsoft Active Directory、OAuth プロバイダーのほか、セッションの長さと、どのグループにどのロールを与えるかを設定します。
settings-page-connection = 接続
settings-page-connection-blurb = ブラウザーやアプリが Hoard に接続する方法です。Hoard のアドレスと、ブラウザーの一部の機能に必要な HTTPS を設定します。
settings-page-performance = パフォーマンス
settings-page-performance-blurb = サーバーの稼働の度合い、サムネイルの作成と保存の方法、受け付ける上限です。
settings-page-performance-blurb-desktop = Hoard の稼働の度合い、サムネイルの作成と保存の方法、受け付ける上限です。
settings-page-issues = 問題
settings-page-issues-blurb = ファイルを開いたり処理したりするときに起きた問題です。展開できなかったアーカイブ、読み取れなかったファイル、失敗したジョブなど。原因を解決してから再試行するか、閉じてください。
settings-page-maintenance = メンテナンス
settings-page-maintenance-blurb = バックアップ、破損の確認、整理を行います。それぞれ一度に 1 つずつ実行され、実行中はこのページを離れても構いません。
settings-page-experimental = 試験運用
settings-page-experimental-blurb = まだ開発中の機能を、全員に有効になる前に試せます。
experiments-what = どれもここでオンにするまではオフです。全員に有効になる前に変わったり、なくなったりすることがあります。オンにした内容はこのブラウザーにだけ保存されます。
experiments-none = いまは試せるものはありません。
experiment-far-copies = メッシュエクスプローラーの遠景コピー
experiment-far-copies-what = 詳細なモデルは、サーバーがその場で作る簡略なコピーとして届くので、検索結果がより多く、より早く表示されます。選んだモデルは十分に小さければ完全に読み込まれ、大きいモデルにはそのためのボタンが出ます。
experiment-tile-spin = ポインターの下でタイルを回す
experiment-tile-spin-what = モデルやマテリアルのタイルにポインターを少し置いてから横に動かすと、モデルや球がそれに合わせて回ります。
news-vertex-colors-title = 頂点カラーで塗られたモデルが色付きで表示されます
news-vertex-colors-body = 頂点カラー（glTF の COLOR_0）で塗られたモデルは、多くのローポリモデルのように、白い形ではなく塗られた色のままサムネイルと計測ビューに表示されるようになり、色で検索しても見つかります。以前に作られたサムネイルはバックグラウンドで描き直されます。
news-unreal-cache-title = Unreal のキャッシュファイルを取り込まないように
news-unreal-cache-body = Unreal のパックには、Unreal Editor が準備したデータのキャッシュ（.ddp ファイル）が入っていることがよくあります。何ギガバイトにもなりますが、Unreal がパックから作り直せるものです。Hoard は新しいパックにこれを取り込まなくなりました。残したい場合は、「パックの追加」で「Unreal のキャッシュファイル（.ddp）を残す」をオンにしてください。
news-motion-2d-title = 2D アニメーションもタイルで動くように
news-motion-2d-body = 動くサムネイルがオンのとき、Spine と DragonBones のスケルトン、Lottie アニメーション、Aseprite ファイル、スプライトシートも、3D アニメーションと同じくタイルにポインターを合わせると短いループを再生します。ブラウザーは開いたときにそれぞれのループを録画します。パック全体なら「このブラウザーでサムネイルを作成」で録画できます。
news-kiwicat-options-title = Kiwicat のモデルがインポート設定を保持
news-kiwicat-options-body = Kiwicat のモデルの横にあるインポート設定ファイル（crate.glb.import）が、ダウンロードやバンドルでモデルと一緒に届くようになりました。モデルの詳細に設定が表示され、サイズは設定されたスケールで表示されます。監視フォルダーは次回のスキャンで取り込みます。アップロードしたパックはもう一度インポートしてください。
news-spine-skel-title = Spine 4.2 の .skel ファイルを再生
news-spine-skel-body = スケルトンをアトラスや画像と一緒にインポートします。詳細画面でスキンを切り替えたり、アニメーションを再生したりできます。
news-unknown-materials-title = マテリアルが欠けているモデルを見つける
news-unknown-materials-body = Hoard がマテリアルを見つけられなかったモデルのスロットや、エクスポーターが lambert1 などの代用マテリアルで埋めたスロットは、真っ白ではなく、Unreal が空のスロットを描くように灰色のチェッカーで描かれるようになりました。material:unknown で検索すると、すべて見つかります。
news-db-log-limit-title = 長いインポート中もライブラリが速く
news-db-log-limit-body = Hoard が忙しい間にデータベースのログがギガバイト単位まで大きくなり、すべてのページが遅くなることはなくなりました。「パフォーマンス」で設定した大きさを超えると空にします。
news-workers-free-memory-title = ほかの作業のためにメモリを残す
news-workers-free-memory-body = Hoard はメモリに余裕があるときだけ、複数のジョブを同時に開始できます。「パフォーマンス」で、同時に実行できる数と、2 件目以降のジョブを開始するのに必要な空きメモリを設定します。コンピューターが空いているときは多くこなし、使っている間は控えめにします。
news-cache-limit-title = Hoard のキャッシュに上限
news-cache-limit-body = Hoard のキャッシュは、Unreal Editor も含めて、パフォーマンス で設定する上限（最初は 200 GB）を超えません。上限に達したときや、ディスクやメモリが足りなくなったときは、パックを次々に失敗させる代わりに、新しい処理を始めずにすべてをキューに残します。Unreal の変換にもそこで専用の上限があり、最初は 1 件ずつです。
news-songs-title = 複数のパートに分かれた曲
news-songs-body = イントロ、ループ、インストゥルメンタル版、レイヤー別などに分かれた音楽が 1 つの曲として表示されます。各セクションを途切れなく再生し、ループを続けたり、曲の途中でバージョンを切り替えたりできます。パートの間違いは曲の詳細で直せます。サウンドを選んで自分でまとめることもできます。
news-unreal-materials-title = Unreal のモデルが本来のマテリアルで
news-unreal-materials-body = Unreal パッケージから書き出したモデルが、サムネイルでも 3D ビューアーでもマテリアル付きで表示されます。部分ごとにそれぞれのマテリアルが付き、葉は形どおりに切り抜かれ、煙は透けて見えます。すでにライブラリにあるモデルは自動で描き直されます。
news-fab-licenses-title = 自己紹介する Fab のパック
news-fab-licenses-body = JamFabSync でダウンロードしたパックは、一緒に保存された Fab の商品情報から名前、販売者、ライセンス、ストアページ、タグを取り込みます。更新後に同じフォルダーをもう一度追加すると、同じパックに入ります。Unreal 以外で作るプロジェクトでは、「hoard credits」コマンドが Unreal Engine 専用ライセンスのパックを警告します。
news-tile-spin-title = { experiment-tile-spin }
news-tile-spin-body = { experiment-tile-spin-what }
settings-page-about = このアプリについて
settings-page-about-blurb = Hoard とは何か、このバージョン、そして Hoard を形作る他の人々の成果。
settings-the-default = 既定値
settings-default-on = オン
settings-default-off = オフ
settings-default-auto = 自動
settings-option-saved = { $name }: { $value }
settings-back-to-default = 既定値に戻す
settings-save = 保存
settings-use = 使用
settings-status-off = オフ

## SettingsPage.vue: 外観

settings-themes = テーマ
settings-look-light = ライト
settings-look-dark = ダーク
settings-look-group =
    { $scheme ->
        [light] ライトテーマ
       *[dark] ダークテーマ
    }
settings-preview =
    確認できるように{ $preview ->
        [light] ライト
       *[dark] ダーク
    }テーマを表示しています。使用中のテーマは{ $used ->
        [light] ライト
       *[dark] ダーク
    }{ $system ->
        [yes] （システムに合わせる）
       *[other] { "" }
    }で、このページを離れると元に戻ります。
settings-preview-back =
    { $used ->
        [light] ライト
       *[dark] ダーク
    }に戻す
settings-look-hint = ライトとダーク（またはシステムに合わせる）は上部バーで切り替えます。

## SettingsPage.vue: ツール

settings-blender-what = .blend、.abc のモデルをバックグラウンドで glTF に変換し、サムネイルと 3D プレビューを作れるようにします。オフの間に追加したパックは、準備ができしだい変換されます。
settings-blender-download = インストール済みの Blender を使うか、blender.org のミラーから Blender 4.5 LTS（約 400 MB）をダウンロードします。
settings-ffmpeg-what = MP3、OGG、Opus のダウンロードをエンコードし、Hoard が自分でデコードできない音声（AAC、M4A、WMA など）を読み取ります。
settings-ffmpeg-download = 必要なエンコーダーを備えたシステムの ffmpeg を使うか、静的ビルド（約 80 MB）をダウンロードします。
settings-tool-reset = { $tool }: 既定値に戻す
settings-tool-no-download = インストール済みの { $tool } を使います。このマシン用のダウンロードできるビルドはないため、インストールするかパスを指定してください。
settings-tool-path = { $tool } のプログラムのパス
settings-mode-off = オフ
settings-mode-auto = 自動
settings-mode-path = このプログラム
settings-tool-looking = 検索中…
settings-tool-downloading = ダウンロード中… 進行状況はアクティビティインジケーターに表示されます
settings-tool-ready = 準備完了: { $detail }
settings-soundfont = MIDI SoundFont
settings-soundfont-what = MIDI ファイルの再生と変換に使う楽器です。
settings-soundfont-file = SoundFont ファイル
settings-soundfont-placeholder = サーバー上で見つかったもの、または組み込み
settings-soundfont-placeholder-desktop = このコンピューターで見つかったもの、または組み込み
settings-soundfont-default = サーバー上で見つかったもの、または組み込み
settings-soundfont-default-desktop = このコンピューターで見つかったもの、または組み込み
settings-soundfont-send = ファイルを選ぶ…
settings-soundfont-sent = MIDI は { $name } で再生されるようになりました

## SettingsPage.vue: 画像検索

settings-clip-heading = 写っている内容で画像を検索
settings-clip-reset = 画像検索: 既定値に戻す
settings-clip-saved-on = 画像検索: オン
settings-clip-saved-off = 画像検索: オフ
settings-clip-what = 探しているもの（「mossy rock」「sci-fi door」「wooden barrel」など）を入力すると、その語句を含む名前のものと並んで、それが写っている画像が表示されます。「これに似たもの」は、同じ色だけでなく同じ種類のものを見つけます。
settings-clip-toggle = 画像検索をオンにする
settings-clip-hint = Google の SigLIP 2 モデルをこのサーバーのプロセッサーで実行するので、外部には何も送られません。オンにすると Hugging Face からモデル（{ $size } MB）をダウンロードし、すべての画像をバックグラウンドで低い優先度で学習します。学習中や検索中は 350～750 MB のメモリを使います。オフにするとモデルは削除されますが、学習した内容は次回のために残ります。
settings-clip-hint-desktop = Google の SigLIP 2 モデルをこのコンピューターのプロセッサーで実行するので、外部には何も送られません。オンにすると Hugging Face からモデル（{ $size } MB）をダウンロードし、すべての画像をバックグラウンドで低い優先度で学習します。学習中や検索中は 350～750 MB のメモリを使います。オフにするとモデルは削除されますが、学習した内容は次回のために残ります。
settings-clip-looking = モデルを探しています…
settings-clip-downloading = モデルをダウンロード中… 進行状況はアクティビティインジケーターに表示されます
settings-clip-ready-empty = 準備完了。画像はパックの追加に合わせて学習されます。
settings-clip-ready-all =
    { $count ->
       *[other] 準備完了: { $count } 枚の画像をすべて学習済みです
    }
settings-clip-learning = 準備完了: 画像を学習中です（{ $total } 枚中 { $done } 枚）
settings-clip-relearning = 新しいモデルがすべての画像を学習するまで、検索には古いモデルが学習した内容を使います。
settings-clip-unavailable = モデルを取得できませんでした: { $detail }。1 時間ごとに再試行します。
settings-clip-where = 実行場所
settings-clip-here = このサーバー: 外には何も出ません
settings-clip-here-desktop = このコンピューター: 外には何も出ません
settings-clip-hosted = ホスト型サービス
settings-clip-hosted-warning = 画像がこのサーバーの外に出ます。ライブラリのすべての画像のサムネイルと、すべての画像検索の語句が { $service } に送られ、料金がかかり、その規約に従って保持されます。
settings-clip-hosted-warning-desktop = 画像がこのコンピューターの外に出ます。ライブラリのすべての画像のサムネイルと、すべての画像検索の語句が { $service } に送られ、料金がかかり、その規約に従って保持されます。
settings-clip-hosted-hint = ここでは何もダウンロードも実行もしません。サービスがすべての画像をまとめて少しずつ学習します。別のサービスやモデルにするとすべて学習し直し、それぞれが学習した内容は戻すときのために残ります。
settings-clip-saved-here = 画像検索: このサーバーで実行
settings-clip-saved-here-desktop = 画像検索: このコンピューターで実行
settings-clip-saved-hosted = 画像検索: { $service } で実行
settings-clip-hosted-unavailable = { $service } を使えませんでした: { $detail }。1 時間ごとに再試行します。
settings-clap-heading = 聞こえ方でサウンドを検索
settings-clap-reset = サウンド検索: 既定値に戻す
settings-clap-saved-on = サウンド検索: オン
settings-clap-saved-off = サウンド検索: オフ
settings-clap-what = 探しているもの（「distant thunder」「glassy UI blip」「footsteps on gravel」など）を入力すると、その語句を含む名前のものと並んで、そのように聞こえるサウンドが表示されます。
settings-clap-toggle = サウンド検索をオンにする
settings-clap-hint = LAION の CLAP モデルをこのサーバーのプロセッサーで実行するので、外部には何も送られません。オンにすると Hugging Face からモデル（{ $size } MB）をダウンロードし、すべてのサウンドの冒頭をバックグラウンドで低い優先度で聴き取ります。学習中や検索中は最大で約 1 GB のメモリを使います。オフにするとモデルは削除されますが、学習した内容は次回のために残ります。
settings-clap-hint-desktop = LAION の CLAP モデルをこのコンピューターのプロセッサーで実行するので、外部には何も送られません。オンにすると Hugging Face からモデル（{ $size } MB）をダウンロードし、すべてのサウンドの冒頭をバックグラウンドで低い優先度で聴き取ります。学習中や検索中は最大で約 1 GB のメモリを使います。オフにするとモデルは削除されますが、学習した内容は次回のために残ります。
settings-clap-ready-empty = 準備完了。サウンドはパックの追加に合わせて学習されます。
settings-clap-ready-all =
    { $count ->
       *[other] 準備完了: { $count } 件のサウンドをすべて学習済みです
    }
settings-clap-learning = 準備完了: サウンドを学習中です（{ $total } 件中 { $done } 件）

## SettingsPage.vue: AI タグ付け

settings-ai-service = サービス
settings-ai-off = オフ
settings-ai-off-hint = パックには組み込みのルールだけでタグを付けます。
settings-ai-local = ローカルモデル
settings-ai-local-hint = Hoard の compose ファイルにある llm サービス（または cargo xtask llm）です。下でモデルをダウンロードしてください。このマシン上で動き、外部には何も送られません。
settings-ai-chatgpt = ChatGPT プラン
settings-ai-chatgpt-hint = API キーの代わりに、ChatGPT の Go、Plus、Pro、Business プランを使います。
settings-ai-openrouter-hint = 1 つのキーで数百のホスト型モデルを使えます。一部は無料です。画像を扱えるモデルには印が付いています。
settings-ai-openai-hint = OpenAI がホストしています。
settings-ai-anthropic-hint = Anthropic がホストし、OpenAI 互換のエンドポイント経由で使います。
settings-ai-gemini-hint = Google がホストし、OpenAI 互換のエンドポイント経由で使います。
settings-ai-ollama-hint = 自分で動かす Ollama サーバーです。ollama という名前のコンテナーでない場合は、アドレスを変更してください。
settings-ai-custom = その他（OpenAI 互換）
settings-ai-custom-hint = OpenAI のチャット API を話すものなら何でも使えます: LM Studio、vLLM、llama.cpp、LiteLLM など
settings-ai-connecting = 接続中…
settings-ai-connected = 接続済み · { $count } 個のモデル
settings-ai-connected-none = 接続しましたが、モデルの一覧がありません。モデルの名前を入力してください
settings-chatgpt-connected-none = 接続しました。モデルの名前を入力してください
settings-ai-takes-images = 画像対応
settings-ai-saved = AI タグ付け: { $service }
settings-ai-saved-off = AI タグ付けはオフです
settings-ai-reset = AI タグ付け: 既定値に戻す
settings-ai-on = オン: { $service } · { $model }
settings-ai-url = アドレス
settings-ai-key = API キー
settings-ai-key-saved = 保存済み（入力すると置き換え）
settings-ai-key-paste = キーを貼り付け
settings-ai-key-optional = なし（任意）
settings-ai-key-remove = 削除
settings-ai-get-key = キーを取得
settings-ai-model = モデル
settings-ai-model-pick = モデルを選ぶか入力
settings-ai-model-name = モデル名
settings-ai-refresh = 更新
settings-ai-connect = 接続
settings-ai-need-key = モデルを表示するには API キーを追加してください
settings-ai-vision = サムネイルも送る（画像を扱えるモデルが必要）
settings-ai-batch = リクエストあたり
settings-ai-batch-unit = 件のアセット（小さいローカルモデルでは少なめ、大きいホスト型モデルでは多めに）

## SettingsPage.vue: ChatGPT のサインイン

settings-chatgpt-account = アカウント
settings-chatgpt-checking = 確認中…
settings-chatgpt-status-as = { $email } としてサインイン中
settings-chatgpt-status = サインイン中
settings-chatgpt-signed-in-as = { $email } として ChatGPT にサインインしました
settings-chatgpt-signed-in = ChatGPT にサインインしました
settings-chatgpt-signed-out = ChatGPT からサインアウトしました
settings-chatgpt-continue = ChatGPT で続ける
settings-chatgpt-sign-out = サインアウト
settings-chatgpt-sign-out-title = ChatGPT からサインアウトしますか？
settings-chatgpt-sign-out-in-use = AI タグ付けは ChatGPT プランを使っているため、もう一度サインインするか別のサービスを選ぶまで停止します。
settings-chatgpt-sign-out-body = Hoard はサインイン情報を破棄し、OpenAI にサインインの終了を伝えます。
settings-chatgpt-manage = 利用状況を管理
settings-chatgpt-finish-before = 開いたウィンドウでサインインを完了してください（
settings-chatgpt-finish-link = もう一度開く
settings-chatgpt-finish-middle = ）。読み込めないページで終わり、そのアドレスが{ " " }
settings-chatgpt-finish-after = { " " }で始まる場合は、そのアドレスをコピーしてここに貼り付けてください:
settings-chatgpt-paste = サインインが終わったページのアドレス
settings-chatgpt-finish = 完了
settings-chatgpt-usage = タグ付けのリクエストは ChatGPT プランの利用量に数えられます。「利用状況を管理」では Hoard の使用量を確認し、上限を設定できます。ChatGPT 側で Hoard との接続を解除するには、chatgpt.com の 設定 → セキュリティとログイン → ChatGPT でサインイン に移動してください。

## SettingsPage.vue: ローカルモデル

settings-local-downloading-progress = ダウンロード中 { $percent }% · { $total } 中 { $done }
settings-local-downloading = ダウンロード中…
settings-local-incomplete = ダウンロードが止まりました
settings-local-failed = 前回は起動に失敗しました
settings-local-in-use-running = 使用中 · 実行中
settings-local-in-use = 使用中
settings-local-starting = 起動中…
settings-local-running = 実行中
settings-local-ready-images = 準備完了 · 画像対応
settings-local-ready-text = 準備完了 · テキストのみ
settings-local-delete-title = { $name } を削除しますか？
settings-local-delete-in-use = AI タグ付けはこのモデルを使っているため、別のモデルを選ぶまで停止します。モデルのファイルはモデルサーバーから削除されます。
settings-local-delete-downloading = ダウンロードを停止し、ここまでダウンロードした分を削除します。
settings-local-delete-body = モデルのファイルはモデルサーバーから削除されます。後でもう一度ダウンロードできます。
settings-local-delete = 削除
settings-local-deleting = 削除中…
settings-local-cancel = キャンセル
settings-local-resume = 再開
settings-local-download = ダウンロード
settings-local-start-before = モデルサーバーを{ " " }
settings-local-start-or = { " " }（開発時は{ " " }
settings-local-start-developing = { " " }）で起動してから、{ " " }
settings-local-start-retry = 再試行
settings-local-start-after = してください。1 つのモデルだけを動かすサーバーでも使えます。その場合は下にモデルの名前を入力してください。
settings-local-list = モデルサーバー上
settings-local-none = まだ何もダウンロードしていません。下から選んでください。モデルはサーバーに保存され、いつでも切り替えられます。
settings-local-catalog = ダウンロードできるモデル
settings-local-size = { $size } GB · { $license }
settings-local-other = Hugging Face の別のモデル
settings-local-other-placeholder = Hugging Face の別のモデル: owner/name-GGUF:Q4_K_M

## SettingsPage.vue: パックの追加

settings-store-pages = ストアページ
settings-store-pages-what = 新しいパックはバックグラウンドでストアから検索され、ストアページ、販売者、ライセンスが設定されます。
settings-store-lookup = ストアページを自動で検索する
settings-unreal = Unreal パッケージ
settings-unreal-reset = Unreal パッケージ: 既定値に戻す
settings-unreal-what = .uasset ファイルの扱い方です。
settings-keep-unreal-cache = Unreal のキャッシュファイル（.ddp）を残す
settings-conv = 変換ルール
settings-conv-what = Hoard が保管するファイルを 1 つの形式に変換して、ライブラリをそろえます。たとえば OBJ と FBX をすべて GLB にします。変換したファイルは元のファイルと置き換わり、名前、タグ、コレクション、リンクを引き継ぎます。監視フォルダー内のファイルは変更されません。
# A checkbox that turns one conversion rule on or off.
settings-conv-rule-on = オン
settings-conv-to = 変換先
# Heading over the file formats a rule converts.
settings-conv-from = 変換元
settings-conv-remove = 削除
settings-conv-remove-label = ルール { $n } を削除
settings-conv-taken = この形式は別のルールで変換されます
settings-conv-upright = 変換時に、パックのモデルの表示と同じようにモデルを立てる（Y が上、+Z 向き）
settings-conv-flac-what = 音はまったく同じまま、容量はおよそ半分になります。ループポイント、キューマーカー、タグなど WAV のほかの情報もすべて FLAC に保持されるので、いつでも WAV を元のとおりに戻せます。浮動小数点や 32 ビットのサンプルを含む WAV は WAV のまま残ります。
settings-conv-add = ルールを追加
# Before a number of days: "Keep originals for [30] days".
settings-conv-keep = 元のファイルの保存期間
settings-conv-keep-days =
    { $count ->
       *[other] 日
    }
settings-conv-keep-what = それまでは、変換したファイルのページから元のファイルに戻せます。テクスチャは変換したモデルにコピーされず、モデルは隣にある画像ファイルを参照します。モデルの .mtl や .bin ファイルは残ります。
settings-conv-save = ルールを保存
settings-conv-revert = 変更を元に戻す
settings-conv-existing = ライブラリにあるファイルを変換
settings-conv-saved = 変換ルールを保存しました。今後追加するパックに適用されます。
settings-conv-converting =
    { $count ->
       *[other] バックグラウンドで { $count } 件のファイルを変換中
    }
settings-conv-nothing = ライブラリに変換が必要なものはありません。
settings-conv-ask-title =
    { $count ->
       *[other] ライブラリにある { $count } 件のファイルを変換しますか？
    }
settings-conv-ask-body =
    { $packs ->
       *[other] { $packs } 個のパックにあります。
    }元のファイルはそれぞれ { $days } 日間保存され、それまではページから元に戻せます。
settings-conv-ask-busy =
    { $count ->
       *[other] { $count } 件はまだ追加中のパックにあります。追加が終わりしだい変換されます。
    }
settings-conv-ask-list = 変換されるファイル
settings-conv-ask-more = …ほか { $count } 件
settings-conv-ask-skipped = そのまま残すもの:
settings-conv-skip-watched =
    { $count ->
       *[other] 監視フォルダー内のファイル { $count } 件
    }
settings-conv-skip-unity =
    { $count ->
       *[other] Unity プロジェクトが名前で参照しているファイル { $count } 件
    }
settings-conv-skip-used =
    { $count ->
       *[other] シーンや別のファイルが名前で参照しているファイル { $count } 件
    }
settings-conv-skip-beside =
    { $count ->
       *[other] 変換済みのコピーがすでにパック内にあるファイル { $count } 件
    }
settings-conv-skip-blender =
    { $count ->
       *[other] Blender がまだ読み込んでいないファイル { $count } 件（設定 → ツール）
    }
settings-conv-ask-new = 保存（新しいパックのみ）
settings-conv-ask-save-convert =
    { $count ->
       *[other] 保存して { $count } 件のファイルを変換
    }
settings-conv-ask-convert =
    { $count ->
       *[other] { $count } 件のファイルを変換
    }
settings-unreal-off = そのままにする
settings-unreal-off-hint = 必要なときにパックのページから変換します。
settings-unreal-keep = 変換して元のファイルを残す
settings-unreal-keep-hint = テクスチャ、サウンド、マテリアルが一般的なフォーマットで取り出され、.uasset も残ります。
settings-unreal-replace = 変換して元のファイルを破棄
settings-unreal-replace-hint = 中身を取り出したら容量を節約します。メッシュは引き続き Unreal ワーカーを待ちます。

## SettingsPage.vue: ダウンロード

settings-tn = テクスチャ名
settings-tn-saved = テクスチャ名を保存しました
settings-tn-reset = テクスチャ名: 既定値に戻す
settings-tn-what = ファイルの名前にかかわらず、マテリアルのマップはマテリアル名と各マップの用途にちなんだ名前で送られます。rock_moss_xeokah0_raw_8K_Normal.png ではなく Rock_Normal.png のようになります。ライブラリ内のファイルには手を付けません。また、一緒に送るモデルや MTL が名前を指定しているマップは、その名前のままにするので、モデルは引き続きマップを見つけられます。
settings-tn-toggle = テクスチャマップにマテリアルにちなんだ名前を付ける
settings-tn-style = スタイル
settings-tn-style-group = 命名スタイル
settings-tn-descriptive = 説明的
settings-tn-short = 短い
settings-tn-custom = 独自
settings-tn-pattern = パターン
settings-tn-hint-name = { " " }はマテリアル、{ " " }
settings-tn-hint-map = { " " }はマップの用途、{ " " }
settings-tn-hint-size = { " " }はセットに複数のサイズがある場合のサイズです（パターンにない場合は末尾に追加されます）。
settings-tn-example = 例
settings-tn-suffixes = マップの種類ごとのサフィックス
settings-tn-slots = GLB のダウンロードでは、独自のファイルがなくモデル内に格納されたテクスチャは、マテリアルとそれが埋めるスロットにちなんだ名前になります。これらのスロットにもサフィックスがあります:
settings-tn-endings = 独自の末尾
settings-tn-endings-what = マテリアルのマップではないテクスチャは元の名前のままですが、次のいずれかで終わる場合は別です。_diff → _BC なら rock_diff.png は rock_BC.png として送られます。2 つ目を空欄にすると、その末尾を取り除きます。
settings-tn-ending-from = 末尾
settings-tn-ending-from-example = _diff
settings-tn-ending-to = 置き換え先
settings-tn-ending-to-example = _BC
settings-tn-ending-add = 末尾を追加
settings-tn-ending-remove = 削除
settings-tn-ending-remove-label = { $ending } を削除

## SettingsPage.vue: 一般と接続

settings-name = 名前
settings-name-what = 上部バー、ブラウザーのタブ、サインインページに表示されるこのサーバーの名前です。Hoard が複数あるときに見分けられます。
settings-name-what-desktop = 上部バーに表示されるこのライブラリの名前です。
settings-address = アドレス
settings-address-what = このブラウザーで開いているアドレスと異なる場合に、ユーザーやアプリが Hoard に接続するためのアドレスです。リバースプロキシ、トンネル、tailnet の名前などで、たとえば https://hoard.example.com のようなものです。Hoard が渡すリンク（Claude などのアプリ向け、サインイン、証明書）にはこのアドレスが使われます。
settings-public-url = 公開アドレス
settings-public-url-placeholder = ブラウザーのアドレスから（例: https://hoard.example.com）
settings-public-url-default = ブラウザーのアドレスから

## ProfilerPanel.vue: 設定 → パフォーマンスの上部にあるプロファイラー

profiler = プロファイラー
profiler-what = 直近 10 分間に Hoard が行っていたことです。表示中は 2 秒ごとに更新されます。メモリ上にのみ保持され、Hoard を再起動すると最初からやり直しになります。
profiler-starting = まもなく最初の計測値が表示されます。
profiler-failed = プロファイラーを読み取れませんでした: { $error }
profiler-cpu = プロセッサー使用率
profiler-cpu-hoard = Hoard
profiler-cpu-machine = マシン全体
profiler-cpu-summary = Hoard はプロセッサーの { $hoard } を使用しており、マシン全体では { $machine } です。
profiler-ram = RAM
profiler-ram-peak = 最大
profiler-ram-of = { $used } / { $total }
profiler-ram-summary = Hoard は RAM を { $hoard } 使用中で、直近 10 分間の最大は { $peak } です。
profiler-serving = 処理中のリクエスト
profiler-working = 実行中
profiler-working-none = バックグラウンドで実行されたものはありません。
profiler-working-more =
    { $count ->
       *[other] ほか { $count } 件。
    }
profiler-requests = リクエストの処理時間
profiler-requests-what = 各棒は 10 秒間のリクエストで、その時間を使われた内容ごとに分けて示します。
profiler-part-db = データベース
profiler-part-db-title = データベースの待機とクエリの実行
profiler-part-disk = ディスク
profiler-part-disk-title = 保存されたファイルの読み取りと、送信データの圧縮
profiler-part-send = 送信
profiler-part-send-title = 送信したデータをネットワークが受け取るまでの待機
profiler-part-other = その他
profiler-part-other-title = 応答の作成
profiler-request-count =
    { $count ->
       *[other] { $count } 件のリクエスト
    }
profiler-requests-none = 直近 10 分間にリクエストはありません。
profiler-slowest = 最も遅いもの: { $route }、{ $time }
profiler-routes = ルート別
profiler-route = ルート
profiler-count = リクエスト数
profiler-average = 平均
profiler-p95 = 遅い方から 5%
profiler-split = 時間の内訳
profiler-sent = 送信量
profiler-portal = インターフェース自体のファイル

## SettingsPage.vue: パフォーマンス

settings-render = 3D サムネイル
settings-render-toggle = 3D モデルのサムネイルをレンダリングする
settings-gpu-on = GPU で実行: { $renderer }
settings-gpu-software = GPU が見つからないため、ソフトウェアで実行（{ $renderer }）
settings-gpu-none = GPU もソフトウェアレンダラーも見つからないため、モデルにサムネイルは付きません
settings-thumbs = サムネイル
settings-thumbs-what = WebP で保存され、圧縮と無劣化のうち小さい方が使われます。元のままの方が小さい小さな画像は、それ自体がサムネイルになります。ここを変更すると、既存のサムネイルはバックグラウンドで作り直されます。
settings-previews-size = プレビュー: { $size }
settings-thumbs-saved = サムネイル: { $quality }
settings-thumbs-size = サイズ
settings-thumbs-size-option = { $px } px
settings-thumbs-quality = 品質 { $quality }。
settings-thumbs-small = 小さめ
settings-thumbs-small-hint = グリッドでは十分ですが、近くで見ると少しぼやけます。
settings-thumbs-balanced = バランス
settings-thumbs-balanced-hint = サムネイルのサイズでは元の画像と見分けにくい品質です。
settings-thumbs-sharp = 鮮明
settings-thumbs-sharp-hint = 「バランス」の約 2 倍のサイズです。
settings-motion-thumbs = アニメーションの動くサムネイル
settings-motion-thumbs-what = 各アニメーションに、タイルにポインターを合わせると再生される短いループ動画も作ります。1 本あたり約 40 KB で、大きなライブラリでは作成にしばらくかかります。オフにすると削除されます。
settings-motion-fps = フレームレート
settings-motion-fps-option = { $fps } fps
settings-motion-fps-what = 滑らかにするほど作成に時間がかかり、容量も増えます。24 fps では 12 fps のおよそ 2 倍、30 fps ではさらに増えます。変更するとすべて作り直されます。
settings-limits = 処理と上限
settings-limits-what = 各項目は、フィールドを離れるか Enter を押すと保存されます。サイズには単位を付けます（100 GB、512 MB、1.5 TB）。数字だけの場合は GB です。
settings-workers = バックグラウンドワーカー
settings-workers-unit = 件のジョブを同時に実行（取り込み、タグ付け、変換）
settings-unreal-workers = Unreal の変換
settings-unreal-workers-unit = 件を同時に実行（ワーカー数の範囲内。1 件ごとにメモリとディスクを大量に使います）
settings-workers-free-memory = 複数のジョブ
settings-workers-free-memory-off = 上で設定した数まで開始する
settings-workers-free-memory-on = メモリに空きがあるときだけ次を開始する
settings-workers-free-memory-unit = % のメモリが空いているときに、2 件目以降のジョブを開始
settings-workers-free-memory-what = 同じコンピューターでのほかの作業のために余裕を残します。空きメモリがこれより少ないと、Hoard はジョブが終わるのを待ってから次を開始します。1 件のジョブは常に実行されます。
settings-max-upload = アップロードの上限
settings-max-upload-unit = ファイルごと
settings-max-expand = パックの上限
settings-max-expand-unit = 展開後
settings-conversion-cache = 変換済みダウンロード
settings-conversion-cache-unit-now = まで保持（現在 { $size }）。最も長く使われていないものから削除します
settings-conversion-cache-unit = まで保持。最も長く使われていないものから削除します
settings-cache-limit = キャッシュの上限
settings-cache-limit-unit = まで（Unreal Editor を含む）
settings-cache-limit-what = キャッシュとは、ライブラリとそのデータベース以外に Hoard が保存するすべてです。サムネイルとプレビュー、展開中のインポート、変換の作業領域、そしてダウンロードしたプログラムとモデル（Unreal Editor を含む）が含まれます。上限に達すると、新しい処理は待機し、実行中の処理は止まってキューに戻ります。Hoard が書き込むディスクの空きがほとんどなくなった場合も処理は止まります。
settings-db-log-limit = データベースのログ
settings-db-log-limit-unit = この大きさになったら空にする。0 で空にしない
settings-db-log-limit-what = Hoard は変更をまずデータベースの横にあるログに書き、あとでデータベースに移します。ジョブやページが読み続けている間はログを最初から使い直せないため、ギガバイト単位まで大きくなり、すべての読み取りが遅くなります。この大きさを超えると Hoard はログを空にします。書き込みを止めるのは長くても 1 秒です。
settings-cache-limit-now = 現在 { $used } 使用中（{ $pct }%）: Unreal Editor { $unreal }、実行中の処理 { $work }、プレビュー { $previews }、ツールとモデル { $tools }
settings-cache-full = キャッシュが上限に達しているため、バックグラウンドの処理は待機しています。上限を上げるか、容量を空けてください。

## SettingsPage.vue: メンテナンス

settings-updates = 更新
settings-version = これは Hoard { $version } です。
settings-update-check = 1 日に 1 回 GitHub で新しいリリースを確認する
settings-desktop-updates = Hoard は起動するたびに新しいリリースを探し、バックグラウンドでダウンロードして、終了するときにインストールします。
settings-backups = 定期バックアップ
settings-backups-what = データベースが自動でバックアップされます。各バックアップは下の履歴に表示されます。
settings-backup-every = バックアップ
settings-backup-off = しない
settings-backup-daily = 毎日
settings-backup-weekly = 毎週
settings-backup-keep = 保持数
settings-backup-keep-unit = 件の最新の定期バックアップ
settings-backup-copy-to = コピー先
settings-backup-copy-to-none = ほかのフォルダーなし
settings-backups-kept = 各バックアップは hoard-auto-…db としてバックアップフォルダーに保存され、ほかのフォルダー（別のディスクや、同期アプリがバックアップするフォルダー）を指定していればそこにもコピーされます。フォルダーはサーバー上のフルパスで指定してください。削除されるのは古い定期バックアップだけで、手動で作ったものは残ります。
about-what = Hoard はゲームアセット（モデル、テクスチャ、サウンド、音楽、スプライトなど）を 1 つのライブラリにまとめ、検索・プレビュー・取り出しができるようにします。アクセスを許可した全員と共有できます。
about-version = バージョン
about-edition = エディション
about-edition-server = サーバー
about-edition-desktop = デスクトップアプリ
about-edition-steam = Steam 版デスクトップアプリ
about-made-by = 制作
about-source = GitHub のソースコード
about-issues = 問題を報告
about-discord = Discord で話しかける
about-steam = Steam の Hoard
about-license = ライセンス
about-license-what = Hoard は MIT No Attribution ライセンスのオープンソースです。自由に使い、変更し、共有できます。
about-downloaded = 必要なときにダウンロード
about-downloaded-what = これらは Hoard に同梱されていません。初めて必要になったときにそれぞれダウンロードされ、それぞれ独自のライセンスに従います。
about-blender = 3D モデルを変換し、サムネイルを作成します。
about-ffmpeg = サウンドや動画を変換し、プレビューを作成します。
about-siglip = 写っている内容から画像を探します。
about-clap = 聞こえ方からサウンドを探します。
about-models = ローカル AI サーバー用に選んだモデルには、その作者のライセンスが適用されます。
about-built-with = 使用しているソフトウェア
about-built-with-what = Hoard を構成するオープンソースライブラリとそのライセンス。
about-steamworks = Steam 版には Steamworks SDK（© Valve Corporation）も含まれています。
about-licenses-loading = 一覧を読み込み中…
about-licenses-failed = 一覧を読み込めませんでした。
about-filter = 名前またはライセンスで絞り込む
about-count = { $shown } / { $total }
about-no-license = ライセンスの記載なし
about-report = 問題を報告…
report-title = 問題を報告
report-what = 問題を調べるために GitHub の issue に必要な情報です。個人的な情報は含まれません。アクセストークン、パスワード、キー、メールアドレス、フォルダーパス内のユーザー名は取り除かれます。送信する前に内容を確認してください。
report-loading = レポートを集めています…
report-failed = レポートを集められませんでした: { $error }
report-log = サーバーの最近のログ
report-copy = コピー
report-copied = レポートをコピーしました。
report-github = GitHub で issue を作成
report-github-hint = 新しい issue にはこの内容が入力されます。ログが長すぎる場合は最後の数行だけが入ります。すべてはコピーで取得できます。
report-close = 閉じる

## アセットの種類（api.ts）

api-kind-texture = テクスチャ
api-kind-vector = ベクターアート
api-kind-sheet = スプライトシート
api-kind-audio = オーディオ
api-kind-model = モデル
api-kind-animation = アニメーション
api-kind-font = フォント
api-kind-shader = シェーダー
api-kind-material = マテリアル
api-kind-video = ビデオ
api-kind-document = ドキュメント
api-kind-data = データ
api-kind-other = その他
api-kind-texture-name = テクスチャ
api-kind-vector-name = ベクターアート
api-kind-sheet-name = スプライトシート
api-kind-audio-name = オーディオ
api-kind-model-name = モデル
api-kind-animation-name = アニメーション
api-kind-font-name = フォント
api-kind-shader-name = シェーダー
api-kind-material-name = マテリアル
api-kind-video-name = ビデオ
api-kind-document-name = ドキュメント
api-kind-data-name = データ
api-kind-other-name = その他

## トースト、ダイアログ、読み込み（ui.ts、UiLayer.vue、lazy.ts）

news-button = 新着 { $count } 件
news-button-title =
    { $count ->
       *[other] Hoard の新着 { $count } 件
    }
news-pip =
    { $count ->
        [1] Hoard の新着
       *[other] ここに新着 { $count } 件
    }
news-title = Hoard の新着情報
news-to-find =
    { $count ->
       *[other] 未確認 { $count } 件
    }
news-close = 閉じる
news-got-it = 了解
news-take-me = 見に行く
news-look-again = もう一度見る
news-none = 今のところ新着はありません。
news-seen-lately = 最近確認したもの
news-stop-pointing = 新着を知らせない
news-point-out = 新着をまた知らせる
news-mark-all = すべて確認済みにする
news-marked-seen =
    { $count ->
       *[other] { $count } 件を確認済みにしました
    }
news-explorer-far-title = メッシュエクスプローラーがより遠くまで見えるように
news-explorer-far-body = 100 m 先までのモデルがサムネイルで表示されます。実寸では各モデルが必要なだけ床のマスを使うように並べ直され、ドラッグで見回すとゲームのようにマウスが固定されます。
news-experiments-title = 新機能をいち早く試す
news-experiments-body = 設定 › 試験運用 に開発中の機能が並びます。どれもブラウザーでオンにするまではオフです。最初は、メッシュエクスプローラーの遠景コピーです。
news-pack-covers-title = パックが自身の画像を表示
news-pack-covers-body = プレビューやスクリーンショットが付いたパックは、それを表紙として使い、パック一覧でポインターを重ねている間とパックのパネルで順に切り替えて表示します。
news-models-read-title = 対応する 3D 形式が増え、Blender も不要に
news-models-read-body = Collada、X3D、VRML、OFF、VRM のモデル、BVH アニメーション、ガウシアンスプラットが、Blender なしでサムネイル、情報、3D ビューアーを持つようになり、GLB としてダウンロードできます。
news-mesh-explorer-title = 検索で見つかったモデルの間を飛び回る
news-mesh-explorer-body = 3D モデルを含む検索結果の上にあるキューブのボタンでメッシュエクスプローラーが開きます。検索で見つかったすべてのモデルが果てしない床に並び、その間を飛び回れます。
news-tag-lookalikes-title = 似ているタグをまとめる
news-tag-lookalikes-body = 複数形、続けて書かれた語、1 文字の抜け、名前空間なしの語と名前空間付きの語など、同じものに見えるタグが一覧になり、まとめるか別物として印を付けられます。
news-mcp-everything-title = AI アプリがあなたと同じことをできるように
news-mcp-everything-body = MCP で接続した Claude などの AI アプリが、サインインに使ったアカウントやトークンとまったく同じ権限で、Hoard の Web アプリでできることをすべて行えるようになりました。
news-themes-title = ライトテーマとダークテーマが 10 種類ずつ
news-themes-body = ライトテーマに Sky、Mint、Apricot、Lemon、ダークテーマに Midnight、Lagoon、Neon が加わりました。新しい見た目は選んだタイルから広がります。
news-tiles-move-title = タイルを動かし続ける
news-tiles-move-body = ライブラリのタイルのアニメーションやアニメーション画像を、ポインターを重ねていなくても常に再生できます。
news-motion-trails-title = アニメーションの軌跡
news-motion-trails-body = アニメーションのサムネイルにキャラクターの動いた道筋が描かれ、今いる位置に点が表示されます。
news-tags-under-title = タグでその下にあるものもすべて見つかる
news-tags-under-body = 検索ボックスにタグを入力すると、その下にあるものもすべて見つかり、前にマイナスを付けるとそれらをすべて除外します。アセットのパネルには、そのタグが属するより広いタグが表示されます。
news-motion-fps-title = 動くサムネイルのフレームレート
news-motion-fps-body = アニメーションのサムネイルを 12、24、30 フレーム/秒で作れるようになりました。
news-text-size-title = 文字の大きさと余白
news-text-size-body = 文字を大きくも小さくも、ページをゆったりともコンパクトにもできます。タイルと上部バーに表示するものも選べます。
news-tag-tree-title = タグの中のタグ
news-tag-tree-body = タグを上位のタグの下に入れると、「乗り物」で検索したときに「車」や「セダン」も見つかります。設定 → タグ か、各タグのページで入れ子にできます。
news-bulk-edit-title = まとめて編集
news-bulk-edit-body = アセットをいくつか選んで E を押すと、タグ、ライセンス、評価などをまとめて変更できます。元に戻すこともできます。
news-backups-title = 定期バックアップ
news-backups-body = データベースを毎日または毎週バックアップし、最新のものをいくつか残して、それぞれを別のフォルダーにもコピーできます。
ui-undo = 元に戻す
ui-today = 今日
ui-yesterday = 昨日
ui-days-ago =
    { $days ->
       *[other] { $days } 日前
    }
ui-notifications = 通知
ui-dismiss = 閉じる
ui-cancel = キャンセル
ui-lazy-loading = { $what }を読み込み中…
ui-lazy-failed = { $what }を読み込めませんでした。
ui-lazy-reload = ページを再読み込み

## ResetButton.vue

reset-title = 既定値に戻す: { $value }
reset-label = 既定値（{ $value }）に戻す

## SizeInput.vue

size-invalid = 100 GB、512 MB、1.5 TB のようなサイズ
size-hint = 100 GB、512 MB、1.5 TB のようなサイズ。数字だけなら GB です

## AuthPanel.vue（設定 → 認証）

auth-load-failed = 認証の設定を読み込めませんでした: { $error }
auth-saved = 保存しました。次のサインインから適用されます。
auth-method-internal = 内部
auth-method-internal-hint = Hoard が管理する名前とパスワードです。設定 → アカウント で追加します。
auth-method-ldap-hint = サインインページで入力された名前とパスワードをディレクトリが確認します。OpenLDAP、FreeIPA、LLDAP、その他の LDAP サーバーが使えます。
auth-method-ad-hint = Windows ドメインのアカウントが、いつもの名前とパスワードでサインインします。
auth-method-oauth-hint = Google、Microsoft、GitHub、Keycloak、Authentik などのプロバイダーに移動して戻ってくる「…でサインイン」ボタンです。
auth-session-unused = 30 日間使われなかったとき
auth-session-1h = サインインから 1 時間後
auth-session-8h = サインインから 8 時間後
auth-session-day = サインインから 1 日後
auth-session-week = サインインから 1 週間後
auth-session-30d = サインインから 30 日後
auth-session-hours =
    { $hours ->
       *[other] サインインから { $hours } 時間後
    }
auth-role-view = 閲覧のみ
auth-role-edit = 変更可
auth-role-admin = 管理者
auth-role-word-view = 閲覧のみ
auth-role-word-edit = 変更可
auth-role-word-admin = 管理者
auth-role-word-default = { $role }（既定のロール）
auth-tls-starttls-hint = 通常の LDAP（ポート 389）を、何かを送る前に TLS に切り替えます。
auth-tls-ldaps-hint = 最初から TLS を使います（ポート 636）。
auth-tls-none = なし
auth-tls-none-hint = パスワードがそのままネットワークを流れます。信頼できるネットワークでのみ使ってください。
auth-test-failed = テストできませんでした: { $error }
auth-preset-custom = その他（OpenID Connect）
auth-preset-custom-note = Keycloak、Authentik、Authelia、Okta、Zitadel など。発行者を入力すると「検出」でアドレスが入力されます。
auth-preset-google-note = Google Cloud Console → API とサービス → 認証情報 で OAuth クライアント（ウェブ アプリケーション）を作成してください。Google はグループを送らないので、ロールは 設定 → アカウント で付けてください。また、Google アカウントを持つ人なら誰でも入れてよい場合を除き、初回サインイン時のアカウント作成はオフにしてください。
auth-preset-microsoft-note = Entra ID → アプリの登録 でアプリを登録してください（下のアドレスへの Web リダイレクト）。自分の組織だけを入れるには、「organizations」をテナント ID に置き換えてください。グループからロールを付けるには、トークン構成 で groups クレームを追加してください。グループ ID が一覧されます。
auth-preset-github-note = GitHub → Settings → Developer settings で OAuth アプリを作成してください。GitHub はグループを送らないので、ロールは 設定 → アカウント で付けてください。また、GitHub アカウントを持つ人なら誰でも入れてよい場合を除き、初回サインイン時のアカウント作成はオフにしてください。
auth-preset-gitlab-note = GitLab → Preferences → Applications（またはインスタンスの管理エリア。その場合はアドレスの gitlab.com を変更してください）でアプリケーションを作成してください。
auth-discovered = プロバイダーのアドレスを入力しました。
auth-copied = コピーしました
auth-copy-failed = コピーできませんでした。選択して手動でコピーしてください
auth-sign-in-with = サインイン方法
auth-own-accounts-still-work = Hoard 自身のアカウントは引き続き自分のパスワードでサインインできるので、ディレクトリやプロバイダーが停止していたり設定を誤っていたりしても締め出されることはありません。
auth-sessions = セッション
auth-sign-out-after = サインアウトさせるタイミング
auth-ldap-server = LDAP サーバー
auth-server-type = サーバーの種類
auth-server-type-custom = カスタム
auth-servers = サーバー
auth-server-n = サーバー { $n }
auth-remove-server-n = サーバー { $n } を削除
auth-remove = 削除
auth-add-server = サーバーを追加
auth-servers-hint = 接続できないときは次のサーバーを試します。
auth-security = セキュリティ
auth-connection-security = 接続のセキュリティ
auth-skip-verify = サーバーの証明書を確認しない（試すときだけ）
auth-ca = 認証局
auth-ca-placeholder = -----BEGIN CERTIFICATE-----  （空欄: システムが信頼するもの）
auth-lookup = ユーザーの検索
auth-anonymously = 匿名
auth-reader-account = 読み取り用アカウント
auth-reader-password = そのパスワード
auth-saved-type-to-replace = 保存済み: 入力すると置き換えます
auth-people-under = ユーザーの場所
auth-name-attribute = 名前の属性
auth-only-matching = 一致するエントリのみ
auth-groups-under = グループの場所
auth-groups-under-placeholder = ou=groups,dc=example,dc=com  （空欄: memberOf のみ）
auth-their-groups = 所属グループ
auth-group-filter-hint = { "{" }dn{ "}" } はその人のエントリ、{ "{" }user{ "}" } はサインインに使った名前です。
auth-test = テスト
auth-test-hint = 各サーバーに接続し、読み取り用アカウントでサインインします。名前とパスワードを入力すると、その人としてもサインインし、Hoard がどう扱うかを表示します。何も保存されません。
auth-test-user = サインインするユーザー
auth-test-user-placeholder = サインインするユーザー（任意）
auth-test-password = その人のパスワード
auth-testing = テスト中…
auth-test-connectivity = 接続をテスト
auth-test-server-ok = 接続でき、読み取り用アカウントでサインインできました
auth-test-signed-in-before = { "" }
auth-test-signed-in-middle = { " " }がサインインしました（
auth-test-signed-in-after = ）。
auth-test-role = ロール: { $role }。
auth-test-no-role = ロール に一覧されたどのグループにも属していないため、拒否されます。
auth-test-groups = グループ: { $groups }
auth-test-no-groups = グループが見つかりません。
auth-provider = プロバイダー
auth-redirect = リダイレクトアドレス
auth-copy = コピー
auth-redirect-hint = Hoard のクライアントを作成するときに、これをプロバイダーに伝えてください。設定 → 接続 の公開アドレス、または今使っているアドレスから作られます。
auth-issuer = 発行者
auth-discover = 検出
auth-client-id = クライアント ID
auth-client-secret = クライアントシークレット
auth-authorization-url = 認可アドレス
auth-token-url = トークンアドレス
auth-userinfo-url = ユーザー情報アドレス
auth-userinfo-placeholder = （空欄: ID トークンで本人を判断）
auth-scopes = スコープ
auth-name-from = 名前の取得元
auth-groups-from = グループの取得元
auth-groups-from-placeholder = （なし）
auth-button = ボタン
auth-button-placeholder = お使いのアカウント
auth-accounts = アカウント
auth-provision = 初めてサインインしたときに Hoard のアカウントを作成する
auth-provision-on-hint = オフの場合は、管理者が先に 設定 → アカウント で各ユーザーを追加します。
auth-provision-off-hint = 管理者が先に 設定 → アカウント で各ユーザーを追加し、サインイン方法を選びます。
auth-open-to-anyone = { $provider } アカウントを持つ人なら誰でも入れます。下に閲覧グループを追加するか、これをオフにして自分でユーザーを追加してください。
auth-new-accounts = 新しいアカウント
auth-roles-from-groups = グループからのロール
auth-roles-hint = 各ロールを与えるグループを、1 行に 1 つ、名前または DN で入力します。一致するうち最も高いロールが適用され、サインインのたびに確認されます。何も入力しない場合、新しいアカウントには上のロールが付き、後で管理者が変更します。「閲覧のみ」にグループを入力すると、一覧にあるグループのメンバーだけがサインインできます。
auth-roles-hint-oauth = 各ロールを与えるグループを、1 行に 1 つ、名前または DN（または groups クレームに一覧されるもの）で入力します。一致するうち最も高いロールが適用され、サインインのたびに確認されます。何も入力しない場合、新しいアカウントには上のロールが付き、後で管理者が変更します。「閲覧のみ」にグループを入力すると、一覧にあるグループのメンバーだけがサインインできます。
auth-saving = 保存中…
auth-save = 保存

## HttpsPanel.vue（設定 → 接続）

https-load-failed = HTTPS を読み込めませんでした: { $error }
https-off-redirecting = HTTPS はオフです。http:// に移動します
https-now-on = HTTPS はオンです
https-saved = 保存しました。新しい接続では新しい証明書が使われます。
https-now-off = HTTPS はオフです
https-http3-failed-toast = HTTP/3 を開始できませんでした: { $error }
https-copied = コピーしました
https-copy-failed = コピーできませんでした。選択して手動でコピーしてください
https-mode-off = オフ
https-mode-off-hint = Hoard は HTTP を提供します。プロキシまたはトンネルで HTTPS を提供できます。
https-mode-own = Hoard の証明書
https-mode-own-hint = Hoard がこのサーバーのアドレス用に作成します。各デバイスに Hoard の認証局を一度インストールすると、そのブラウザーが信頼するようになります。
https-mode-custom = 自分の証明書
https-mode-custom-hint = tailscale cert や Let’s Encrypt などで、すでに持っている証明書です。何もインストールしなくてもブラウザーが信頼します。
https-untrusted-own = このブラウザーはまだ { $host } についてこれを信頼していません。下から Hoard の認証局をインストールしてください。警告が表示されますが、クリックして先に進めます。
https-untrusted-uncovered = このブラウザーはまだ { $host } についてこれを信頼していません。証明書がこのアドレスを対象にしていません。警告が表示されますが、クリックして先に進めます。
https-untrusted = このブラウザーはまだ { $host } についてこれを信頼していません。警告が表示されますが、クリックして先に進めます。
https-now = 現在
https-start-failed = HTTPS は設定されていますが、開始できませんでした: { $error }
https-on-port = HTTPS はオンで、http:// と同じポート { $port } を使っています。
https-using-it = このブラウザーは HTTPS で接続されています。
https-open = { $url } を開く
https-trusted = このブラウザーは信頼しています。
https-cert-for-before = 対象:{ " " }
https-cert-for-after = 、{ $date }まで有効な証明書です。
https-cert-for-after-own = 、{ $date }まで有効な証明書です（自動で更新されます）。
https-not-covered-before = 今使っているアドレス{ " " }
https-not-covered-after = { " " }は対象外です。
https-is-off = Hoard 自体の HTTPS は無効です。
https-addresses = アドレス
https-addresses-hint = 証明書は、Hoard が見つけたアドレスと、追加したアドレス（ルーターが付けた名前、Tailscale の名前）を対象にします。
https-remove-name = { $name } を削除
https-another-address = 別のアドレス
https-another-address-placeholder = 別のアドレス（例: nas.local）
https-add = 追加
https-your-cert = あなたの証明書
https-saved-cert-before = 保存済み:{ " " }
https-saved-cert-after = （発行者: { $issuer }、{ $date }まで有効）。置き換えるには新しいものを貼り付けてください。
https-pem-before = 証明書（チェーンを含む）と秘密鍵を PEM テキストで入力してください。{ " " }
https-pem-after = { " " }で始まるファイルです。
https-certificate = 証明書
https-choose-file = ファイルを選択…
https-private-key = 秘密鍵
https-checked-before = 対象:{ " " }
https-checked-after = 、発行者: { $issuer }、{ $date }まで有効。
https-checked-after-days =
    、発行者: { $issuer }、{ $date }まで有効（{ $days ->
       *[other] 残り { $days } 日
    }）。
https-self-signed = 自己署名です。ブラウザーが警告を表示します。
https-key-matches = 鍵は一致しています。
https-where-to-get = 入手方法
https-get-tailscale-before = tailnet で HTTPS をオンにしてから、サーバーで{ " " }
https-get-tailscale-after = { " " }を実行し、2 つのファイルをアップロードしてください。有効期間は 90 日なので、期限が切れる前にもう一度実行してアップロードし直してください。
https-get-acme-title = Let’s Encrypt などの ACME クライアント
https-get-acme-before = （certbot、acme.sh、lego）で自分のドメイン用に取得し、{ " " }
https-get-acme-and = { " " }と{ " " }
https-get-acme-after = { " " }をアップロードしてください。
https-get-proxy-title = リバースプロキシ
https-get-proxy = （Caddy、Traefik、nginx、Cloudflare Tunnel）が証明書を持っている場合は、ここでは HTTPS をオフにし、プロキシから Hoard へは通常の http:// で送らせてください。
https-trying = 試しています…
https-apply = 適用
https-apply-hint = Hoard はまず新しい設定を試し、うまくいかなければ今の設定を保ちます。
https-trust-title = デバイスで Hoard を信頼する
https-download-ca = hoard-ca.crt をダウンロード
https-trust-hint = 各デバイスに Hoard の認証局を一度インストールすると、そのブラウザーがこのサーバー（と、Hoard が今後このサーバー用に作る証明書）を信頼します。保証できるのはこの Hoard だけです。フィンガープリント（SHA-256）:
https-ca-windows = ファイルを開く → 証明書のインストール → 現在のユーザー → 証明書をすべて次のストアに配置する → 参照 → 信頼されたルート証明機関 → 完了。ブラウザーを再起動してください。
https-ca-macos = ファイルを開くと、キーチェーンアクセスに追加されます。そこで「{ $subject }」をダブルクリック → 信頼 → この証明書を使用するとき: 常に信頼。
https-ca-ios-title = iPhone と iPad
https-ca-ios = Safari でダウンロードして許可します。設定 → ダウンロード済みのプロファイル → インストール。次に 設定 → 一般 → 情報 → 証明書信頼設定 →「{ $subject }」をオンにします。
https-ca-android = 設定 → セキュリティ → その他のセキュリティ設定 → 暗号化と認証情報 → 証明書のインストール → CA 証明書 を選び、ファイルを選択します。（名前は機種によって少し異なります。設定で「証明書」を検索してください。）
https-ca-linux-1 = Debian と Ubuntu:{ " " }
https-ca-linux-2 = 。Fedora と Arch:{ " " }
https-ca-linux-3 = 。Linux の Chrome は独自の一覧を持っています: 設定 → プライバシーとセキュリティ → セキュリティ → 証明書の管理 → インポート。
https-ca-firefox = Firefox は独自の一覧を持っています: 設定 → プライバシーとセキュリティ → 証明書 → 証明書を表示 → 認証局証明書 → インポート で、「この認証局によるウェブサイトの識別を信頼する」にチェックを入れます。
https-ca-cli-title = hoard コマンドラインツール
https-ca-cli-before = { "" }
https-ca-cli-middle = { " " }を使うか、パスを{ " " }
https-ca-cli-after = { " " }に設定してください。
https-options = オプション
https-redirect = ほかのデバイスのブラウザーを http:// から https:// に転送する
https-redirect-hint = 転送されるのはページの読み込みだけです。hoard コマンドラインツール、Unreal ワーカー、スクリプト、AI アプリは http:// のまま動作し、サーバー自体の http://localhost も同様です。
https-http3-hint-before = 不安定な Wi-Fi やスマートフォンで速くなります。HTTPS と、TCP に加えて UDP ポート { $port } を開くことが必要です（Docker では{ " " }
https-http3-hint-after = ）。
https-http3-running = 動作中。
https-http3-waits = HTTPS がオンになると開始します。
https-http3-failed = HTTP/3 を開始できませんでした: { $error }
https-lockout-title = 締め出されたときは
https-lockout-1 = サーバー自体の{ " " }
https-lockout-2 = { " " }は、常に通常の http:// で使えます。または、サーバーのコマンドラインから HTTPS をオフにして Hoard を再起動してください:{ " " }
https-lockout-3 = { " " }（Docker では{ " " }
https-lockout-4 = { " " }の後に{ " " }
https-lockout-5 = ）。

## AccountPanel.vue（設定 → アカウント）

account-role-view = 閲覧のみ
account-role-view-hint = 検索、プレビュー、ダウンロード
account-role-edit = 変更可
account-role-edit-hint = 加えて、追加、変更、タグ付け、コレクション、アーカイブ
account-role-admin = 管理者
account-role-admin-hint = 加えて、設定、アカウント、メンテナンス、完全な削除
account-source-internal = Hoard のパスワード
account-source-ldap = { $directory } のパスワード
account-source-oauth = { $provider } でサインイン
account-source-word-directory = ディレクトリ
account-load-failed = アカウントを読み込めませんでした: { $error }
account-failed = { $what }: { $error }
account-password-failed = パスワードを変更できませんでした
account-password-changed = パスワードを変更しました。ほかのデバイスはサインアウトされました。
account-add-failed = { $name } を追加できませんでした
account-added = { $name } はサインインできるようになりました。
account-role-failed = { $name } の権限を変更できませんでした
account-remove-title = { $name } を削除しますか？
account-remove-body = すべての場所でサインアウトされ、再びサインインすることはできません。その人がライブラリに追加したものは削除されません。
account-remove = 削除
account-remove-failed = { $name } を削除できませんでした
account-token-failed = トークンを作成できませんでした
account-copied = コピーしました
account-copy-token-failed = コピーできませんでした。トークンを選択して手動でコピーしてください
account-copy-failed = コピーできませんでした。選択して手動でコピーしてください
account-revoke-title = 「{ $name }」を無効にしますか？
account-revoke-body = これを使っているものは、今後すべて拒否されます。
account-revoke = 無効にする
account-revoke-failed = 「{ $name }」を無効にできませんでした
account-disconnect-title = { $app } の接続を解除しますか？
account-disconnect-body = 今後は拒否され、Hoard を使うには再び接続する必要があります。
account-disconnect = 接続を解除
account-disconnect-failed = { $app } の接続を解除できませんでした
account-guest-failed = 変更できませんでした
account-never = なし
account-you = あなた
account-sign-out = サインアウト
account-signed-in-as-before = { "" }
account-signed-in-as-admin = { " " }としてサインインしています。管理者です。
account-signed-in-as-edit = { " " }としてサインインしています。ライブラリを変更できます。
account-signed-in-as-view = { " " }としてサインインしています。閲覧はできますが、何も変更できません。
account-app-signin = Hoard アプリが自動でサインインするので、パスワードはありません。エンジンのプラグインや hoard コマンド用のアクセストークンは下で作成できます。
account-password-at-provider = パスワードはサインインに使うプロバイダーが管理しているので、そちらで変更してください。
account-password-at-directory = パスワードはサインインに使うディレクトリが管理しているので、そちらで変更してください。
account-current-password = 現在のパスワード
account-new-password = 新しいパスワード
account-new-password-again = 新しいパスワード（確認）
account-change-password = パスワードを変更
account-password-mismatch = 新しいパスワードが一致しません。
account-password-rule = 8 文字以上。
account-people = ユーザー
account-people-hint = 各ユーザーは、閲覧のみ（検索、プレビュー、ダウンロード）、ライブラリの変更も可能（追加、編集、タグ付け、コレクション、アーカイブ）、または管理者（設定、アカウント、メンテナンス、完全な削除も可能）のいずれかになります。
account-you-tag = （あなた）
account-signs-in-oauth = OAuth プロバイダーでサインイン
account-signs-in-directory = ディレクトリでサインイン
account-since = { $date }から
account-what-can-do = { $name } の権限
account-name = 名前
account-how-sign-in = サインイン方法
account-password-label = パスワード（8 文字以上）
account-password-placeholder = パスワード（8 文字以上）
account-what-they-can-do = 権限
account-add = 追加
account-ai-apps = Claude とその他の AI アプリ
account-ai-apps-hint = このアドレスを Claude または任意の MCP アプリに追加します。初回はここでブラウザーから許可し、その後はあなたとしてアセットを検索、取得し、説明とタグを付けられます。
account-claude-setup = Claude への追加方法
account-mcp-address = Hoard の MCP アドレス
account-copy = コピー
account-claude-code-1 = { "" }
account-claude-code-2 = { " " }を実行し、{ " " }
account-claude-code-3 = { " " }でサインインします。{ " " }
account-claude-code-4 = { " " }でパックの説明を書きます。
account-claude-ai = 設定 → コネクタ → カスタムコネクタを追加 でアドレスを貼り付け、「連携させる」を押します。これらは Anthropic のサーバーから接続するので、Hoard にインターネットから HTTPS で到達できる必要があります。
account-claude-ai-local = 設定 → コネクタ → カスタムコネクタを追加 でアドレスを貼り付け、「連携させる」を押します。これらは Anthropic のサーバーから接続するので、Hoard にインターネットから HTTPS で到達できる必要があります（このアドレスは到達できません。設定 → 接続 で公開アドレスを設定してください）。
account-connection-meta = { $user } が { $since } から使用 · 最終使用 { $used }
account-no-apps = 接続されたアプリはまだありません。
account-live = いま Hoard を使っているアプリ
account-live-hint = 直近 10 分以内に Hoard に何かを求めたアプリです。自動で更新されます。
account-live-last = 最後: { $what } · { $when } · リクエスト: { $calls }
account-tokens = アクセストークン
account-tokens-intro = ブラウザーからサインインできないもの向け：スクリプト、コマンドライン、MCP クライアント、Unreal ワーカー。それぞれ、あなたにできる範囲で選んだことができますが、アカウントやトークンの管理はできません。
account-lasting = 長期トークン
account-lasting-intro = コマンドライン、スクリプト、Unreal ワーカー向け。一度だけ表示され、取り消すまで使えます。
account-bearer = MCP クライアントやその他のプログラムは、次のヘッダーで送信します：
account-tokens-admin = あなたには全員のトークンと接続されたアプリが表示されます。ほかの人には自分のものだけが表示されます。
account-made-before = { "" }
account-made-after = : 今すぐコピーしてください。再び表示されることはありません。
account-new-token = 新しいトークン
account-cli-1 = CLI の場合:{ " " }
account-cli-2 = 、または{ " " }
account-cli-3 = { " " }に設定してください。
account-done = 完了
account-token-meta = { $made } に作成 · 最終使用 { $used }
account-token-meta-by = { $made } に { $by } が作成 · 最終使用 { $used }
account-no-tokens = トークンはまだありません。
account-token-name = 使うもの
account-token-name-placeholder = 使うもの（例: 「Unreal ワーカー」）
account-token-role = 権限
account-make-token = トークンを作成
account-guests = ゲスト
account-guests-allow = サーバーに到達できる人なら誰でも、サインインせずに閲覧できるようにする
account-guests-hint = 検索、プレビュー、ダウンロードはできますが、追加、変更、削除や、設定の表示はできません。

## SignIn.vue

signin-create-title = アカウントを作成
signin-title = サインイン
signin-setup-lede = このサーバーにはまだアカウントがありません。ここで作るアカウントはすべての操作ができます。ほかの人のアカウントは、後で 設定 → アカウント から追加してください。
signin-overlay-lede = ここでは誰でも閲覧できますが、変更にはアカウントが必要です。
signin-with = { $provider } でサインイン
signin-or-password = または名前とパスワードで
signin-username = ユーザー名
signin-name = 名前
signin-new-password = 新しいパスワード
signin-password = パスワード
signin-password-rule = 8 文字以上。
signin-confirm-password = パスワードの確認
signin-mismatch = 2 つのパスワードが一致しません。
signin-setup-code = セットアップコード
signin-setup-code-hint-before = このサーバーに{ " " }
signin-setup-code-hint-after = { " " }で与えられたコードです。
signin-creating = 作成中…
signin-signing-in = サインイン中…
signin-create = アカウントを作成
signin-submit = サインイン
signin-keep-browsing = 閲覧を続ける
signin-directory-hint = { $directory } の名前とパスワードを使ってください。
signin-forgot-1 = Hoard のパスワードを忘れた場合は、サーバーで{ " " }
signin-forgot-2 = （Docker では{ " " }
signin-forgot-3 = ）を実行すると新しいパスワードを設定できます。

## SetupWizard.vue（新しいサーバーへの初回アクセス）

setup-title = ライブラリをどこに置きますか？
setup-lede = Hoard がパックを保存するサーバー上のフォルダーを選ぶか、すでにあるパックのフォルダーを指定してください。ほかのディスクの保存場所は、後で設定から追加できます。
setup-lede-desktop = Hoard がパックを保存するフォルダーを選ぶか、すでにあるパックのフォルダーを指定してください。ほかのディスクの保存場所は、後で設定から追加できます。
setup-unreachable = サーバーに接続できませんでした: { $error }
setup-unreachable-desktop = Hoard が応答していません: { $error }
setup-try-again = もう一度試す
setup-loading = 読み込み中…
setup-start = ライブラリを開始
setup-ready = ライブラリの準備ができました
setup-managed-before = 新しいパックは{ " " }
setup-managed-after = { " " }に入ります。ページのどこかにファイル、フォルダー、アーカイブをドロップして、最初のパックを追加してください。
setup-watched-before = Hoard は{ " " }
setup-watched-after = { " " }を監視しています。パックは見つかりしだい表示されます。アップロードもするには、設定 → ライブラリの保存場所 から Hoard が管理するライブラリを追加してください。
setup-open = ライブラリを開く

## ConnectApp.vue（Claude などのアプリがサインインを求めるとき）

connect-title = { $app } を接続しますか？
connect-lede-1 = { " " }は、{ " " }
connect-lede-2 = { " " }として、この Hoard のすべてを検索、ダウンロード、説明、タグ付けできるようになります。アカウントやアクセストークンは管理できません。
connect-back-before = 完了すると{ " " }
connect-back-after = { " " }に戻ります。設定 → アカウント でいつでも接続を解除できます。
connect-allow = 許可
connect-cancel = キャンセル
connect-failed = このアプリは接続できません
connect-go-library = ライブラリへ移動
connect-checking = 確認中…

## InsecureNotice.vue（通常の http:// のときに表示される行）

insecure-text = ここは通常の http:// なので、いくつかの機能には HTTPS が必要です: WebGPU による 3D、最新のクリップボード、Hoard のアプリとしてのインストール、Claude コネクタ。
insecure-switch = https:// に切り替える
insecure-set-up = HTTPS を設定
insecure-dismiss = 今後表示しない

## FormatWizard.vue（設定 → ストアファイル → ストアのファイルを Hoard に教える）

formatwizard-too-big = このファイルは大きすぎて、ストアのファイルとして読み取れません。
formatwizard-not-json = このファイルは有効な JSON ではないので、テキストとして表示しています。
formatwizard-read-failed = ファイルを読み取れませんでした: { $error }
formatwizard-back-title = フォームに戻りますか？
formatwizard-back-body = TOML での変更は失われます。フォームは手元の内容からフォーマットを書き直します。
formatwizard-back-to-form = フォームに戻る
formatwizard-miss-name = このフォーマットのファイル名に { $file } が含まれていません。「ファイル」に追加してください。
formatwizard-miss-not-the-stores = ストアのファイルを識別する手がかりが、このファイルにありません。「識別方法」を変更してください。
formatwizard-miss-no-title = このファイルにタイトルが見つかりません。タイトルを選んでください。
formatwizard-miss-short-name = 名前が対象外
formatwizard-miss-short-not-the-stores = ストアのものではない
formatwizard-miss-short-no-title = タイトルなし
formatwizard-saved-packs =
    { $file } を保存しました。{ $packs ->
       *[other] { $packs } 個のパック
    }を読み直しています。
formatwizard-saved = { $file } を保存しました。
formatwizard-save-failed = フォーマットを保存できませんでした: { $error }
formatwizard-zip-failed = zip を作成できませんでした: { $error }
formatwizard-stop-title = このファイルを教えるのをやめますか？
formatwizard-stop-body = フォーマットは保存されません。
formatwizard-stop = やめる
formatwizard-label = フォーマットウィザード
formatwizard-changing = { $name } を変更中
formatwizard-starting-from = { $name } をもとに作成中
formatwizard-title = ストアのファイルを Hoard に教える
formatwizard-place-1 = { "" }
formatwizard-place-2 = （パック:{ " " }
formatwizard-place-3 = ）
formatwizard-edit-toml = TOML として編集
formatwizard-file-reference = 参照用のファイル。
formatwizard-click-json = ファイル内の{ $field }をクリックしてください。
formatwizard-click-text = ファイル内の{ $field }をクリックするか、選択してください。
formatwizard-pick-first = 右側でフィールドを選んでから、ここでその値をクリックしてください。
formatwizard-loading = 読み込み中…
formatwizard-the-format = フォーマット
formatwizard-syntax-before = 構文は{ " " }
formatwizard-syntax-after = { " " }に書かれています。
formatwizard-store = ストア
formatwizard-store-placeholder = ストアの名前（例: Kenney）
formatwizard-files = ファイル
formatwizard-recognize = 識別方法
formatwizard-recognize-json = ストアのファイルだけが持つキー
formatwizard-recognize-text = ストアのファイルだけが持つ行
formatwizard-recognize-hint = 1 行に 1 つ。どれか 1 つが一致すれば十分です。ほかのファイルが同じ名前を持つときに必要です。
formatwizard-seller = 販売者
formatwizard-seller-placeholder = ファイルに書かれていないとき
formatwizard-tags = タグ
formatwizard-tags-placeholder = 説明するものすべてに付けるタグ（カンマ区切り）
formatwizard-fields = フィールド
formatwizard-selector = { $field } のセレクター
formatwizard-clear = { $field } をクリア
formatwizard-pick = 選択
formatwizard-what-it-reads = 読み取る内容
formatwizard-read-title = タイトル
formatwizard-read-seller = 販売者
formatwizard-read-license = ライセンス
formatwizard-read-url = ストアページ
formatwizard-read-kind = 種類
formatwizard-read-tags = タグ
formatwizard-read-origin = 作成ツール
formatwizard-read-size = サイズ
formatwizard-also = { $format } もこのファイルを読み取ります。このフォーマットが先に試されます。
formatwizard-library =
    { $packs ->
       *[other] { $packs } 個のパック
    }にある{ $files ->
       *[other] { $files } 個のファイル
    }が対象の名前を持っています。試した { $tried } 個のうち { $read } 個を読み取れます。
formatwizard-library-none = ライブラリには対象の名前を持つファイルがありません。
formatwizard-share = 共有する
formatwizard-share-hint = フォーマットと、そのサンプルとしてのこのファイル、サンプルの読み取り結果を、Hoard のリポジトリと同じ構成でまとめた zip です。送ってもらえれば全員が使えるようになります。先に、サンプルから共有すべきでないものを取り除いてください。
formatwizard-sample = 共有するサンプル
formatwizard-download = { $file } をダウンロード
formatwizard-close = 閉じる
formatwizard-use = ここで使う
formatwizard-cancel = キャンセル
settings-unreal-editor-what = { unreal-epic }
settings-unreal-download = コンパイル済みのLinux x86-64エディターをHoardのツールフォルダーにダウンロードします。アーカイブとインストールに数十GBの空き容量が必要です。
settings-unreal-github-step-link-go = 連携の方法
settings-unreal-github-step-token = read:packages だけにチェックを入れた GitHub トークン（classic）を作成してください。
settings-unreal-github-step-token-go = トークンを作成
settings-unreal-github-user = GitHub ユーザー名
settings-unreal-github-token = トークン
settings-unreal-github-token-kept = 保存済み（置き換えるには新しいトークンを入力）
settings-unreal-github-save = サインインを保存
settings-unreal-github-forget = 接続を解除
settings-unreal-github-saved = GitHub サインインを保存しました。ダウンロードを再試行しています
settings-unreal-github-forgotten = GitHub の接続を解除しました
settings-unreal-github-from-server = このサーバーには独自のサインインも設定されています（GHCR_TOKEN_FILE または DOCKER_CONFIG）。ここに保存されていない場合はそれが使われます。
settings-unreal-github-connect = GitHub を接続…
settings-unreal-github-connect-title = GitHub を接続
settings-unreal-github-connect-why = Epic は Epic Games とリンクした GitHub アカウントに Unreal Editor を公開しています。Hoard が求めるのはパッケージの読み取りだけです。
settings-unreal-github-sign-in = GitHub でサインイン
settings-unreal-github-enter-code = クリックすると GitHub が新しいタブで開きます。そこでこのコードを入力してください。
settings-unreal-github-waiting = GitHub を待っています…
settings-unreal-github-expired = コードの有効期限が切れました。
settings-unreal-github-denied = GitHub でサインインがキャンセルされました。
settings-unreal-github-failed = GitHub からコードを取得できませんでした。
settings-unreal-github-again = 新しいコードを取得
settings-unreal-github-before = 始める前に
settings-unreal-github-before-what = GitHub を Epic Games アカウントにリンクし、GitHub からメールで届く EpicGames の招待を承認してください。
settings-unreal-github-use-token = 代わりにトークンを使う
settings-unreal-github-use-sign-in = 代わりに GitHub でサインイン
settings-unreal-github-no-password = パスワードが Hoard に渡ることはありません
# Shown once GitHub is connected; $user is the GitHub user name.
settings-unreal-github-connected = { $user } として接続しました。ダウンロードを再試行します
# $user is the GitHub user name Unreal Editor is downloaded as.
settings-unreal-github-as = { $user } として接続中
settings-unreal-github-as-what = Unreal Editor はこの GitHub アカウントでダウンロードされます。
settings-unreal-github-none = GitHub は接続されていません
settings-unreal-github-none-what = エディターのダウンロードに必要です。
settings-unreal-github-change = 変更…
settings-unreal-image = Unreal のバージョンまたはイメージ
settings-unreal-project = Unreal プロジェクト（任意）
settings-unreal-project-what = エディターが特定のプロジェクト向けにコンパイルされている場合は、そのプロジェクトの名前か .uproject ファイルを指定してください。書き出しでは、そのプロジェクトのプラグイン設定が使われます。プロジェクト自体が開かれたり変更されたりすることはありません。
settings-editor-path = インストール済みの { $tool } の実行ファイルのパスを入力してください。自動インストールは Docker でのみ利用できます。
error-unreal-image = Unreal 5 のバージョン、Epic の dev/dev-slim バージョンタグ、または Epic の SHA-256 イメージ参照を入力してください。
error-github-no-app = このサーバーにはサインインに使う GitHub アプリがありません。代わりにトークンを使ってください。
error-github-unreachable = GitHub に接続できません。
# $reason is GitHub's own explanation, in English.
error-github-refused = GitHub がサインインを拒否しました: { $reason }

## Fab account sync

fab-title = Fab
fab-what = { store-wizard-help }
fab-login = Epicでサインイン
fab-paste = { fab-code-invalid }
fab-sync = { store-wizard-open }
fab-pause = { upload-cancel }
fab-counts = 待機中: { $imported } · 変更なし／スキップ: { $skipped } · 失敗: { $failed }
fab-code-invalid = EpicのサインインページのauthorizationCodeまたはJSONを貼り付けてください。
fab-signin-failed = Epicへのサインインに失敗しました。ページを開き直して新しいコードを取得してください。
fab-sync-failed = { store-wizard-failed }
news-explorer-navigation-title = { explorer-title }
news-explorer-navigation-body = 左＋右ボタンを押してドラッグで平行移動 · 実寸表示では、大きいモデルをより遠くから読み込みます。

## Store account and catalog imports

stores-itch = APIキーを使って所有するitch.ioのアセットパックをインポートします。ゲームとツールはスキップします。
stores-catalog = { store-wizard-help }
stores-blenderkit = BlenderKitのAPIキーを使ってブックマークしたモデルとHDRIをインポートします。有料アセットにはアカウントの利用権限が必要です。シーンとプロシージャルマテリアルはスキップします。
stores-start = { settings-ai-connect }
stores-invalid = APIキーとインポート設定を確認してください。
stores-connect-failed = 接続できませんでした。APIキーとネットワーク接続を確認してください。
stores-sync-failed = { store-wizard-failed }
server-issues-server = サーバーエラー
server-issues-server-blurb = 予期しないサーバー障害と運用上の警告です。不具合を報告する際は、これらの詳細を含めてください。
store-wizard-open = アイテムを選択
store-wizard-new = 新規を選択
store-wizard-known = インポート履歴あり
store-wizard-fresh = 新規
store-wizard-review = インポート内容を確認
store-wizard-import = 選択項目をインポート
store-wizard-back = 戻る
store-wizard-more = さらに表示
store-wizard-help = 一度だけインポートするアイテムを選びます。新規アイテムは初期選択されます。削除やサインアウト後も過去のインポートを記憶します。自動同期は行いません。
store-wizard-force = 選択したインポート済みアイテムを再インポートします。既存のアセットと編集内容をすべて置き換え、削除したファイルも復元します。
store-phase-catalog = ライブラリを読み込み中…
store-phase-download = ダウンロード中…
store-phase-inspect = 移植可能なアセットを確認中…
store-phase-extract = 展開中…
store-wizard-failed = インポートを完了できませんでした。接続を確認するか、再度サインインしてください。
news-store-import-title = Hoardで使えるストアが増えました
news-store-import-body = 設定 → 追加から、Fabとitch.ioの購入品、Poly HavenとambientCGのカタログ、BlenderKitのブックマークをインポートできます。 { store-wizard-help }
store-wizard-progress = { $bytes } · { $seconds } · { upload-files-of }
store-import-items = アイテム: { $done } / { $total }
quicky-intro = アシスタントやチームメイトに渡す一度だけ使えるリンクです。引き換えた人が自分のトークンを受け取り、使われないままだと削除されます。
quicky-summary = { $role } · { $minutes }以内に引き換え · { $days }使われないと削除
quicky-options = オプション
quicky-made = { $name }：このリンクをアクセスを渡したい相手に送ってください。{ $at }まで、一度だけ使えます。
quicky-limits = 引き換え期限は1～1440分、未使用期間は1～365日で指定してください。
quicky-invalid = このリンクは期限切れ、取り消し済み、または引き換え済みです。
quicky-minutes = 引き換え期限（分）
quicky-days = 未使用期間（日）
quicky-make = クイックリンクを作成
quicky-expires = 引き換え待ち（{ $at }まで）
quicky-idle-note = { $days }日間使われないと削除されます。
quicky-claim-hint = 一度だけ引き換えてアクセストークンを取得してください。このページを離れる前にコピーしてください。
quicky-claim = トークンを取得
unreal-epic = 「パックの追加 → Fab」でEpicに接続してください。自動モードではLinuxエディターをダウンロードし、保留中のエクスポートを実行します。
quicky-title = クイックリンク
quicky-link = 作成したクイックリンク
quicky-api = API
news-quicky-access-title = { quicky-title }
news-quicky-access-body = { quicky-intro }
news-unreal-project-title = Unreal Editor
news-unreal-project-body = { unreal-epic } { unreal-browser-help } { settings-unreal-project-what }
https-browser-http = このブラウザーは HTTP で接続されています。
https-proxy = プロキシまたはトンネルが、このブラウザーへの HTTPS 接続を提供しています。
https-server = Hoard の HTTPS
unreal-browser-link = Epic の ZIP ダウンロードリンク
unreal-browser-help = Epic がブラウザーでの確認を求めた場合は、Epic のサイトから Linux 用 ZIP のダウンロードリンクをコピーしてください。リンクは保存されません。
news-measured-views-title = { measured-heading }
news-measured-views-body = モデルのページでは、メートル単位のグリッドの上に6方向から見た姿を、サイズ、推定した素材と重さとともに表示します。各ビューの下のボタンでその面を正面にできます。エージェントもMCPで同じ画像を受け取れます。
news-pack-cards-title = パックをカードで
news-pack-cards-body = パックのページでは、各パックを大きなカバーと中身を種類ごとに示すバー付きのカードで表示します。状態は準備ができていない間だけ表示され、フィルターは 1 行に収まります（スマートフォンでは「フィルター」の中）。
news-quiet-tags-title = 絞り込めるタグだけ
news-quiet-tags-body = サイドバーは、すべての結果がすでに持っているタグ（サウンドを見ているときの sfx など）を省きます。選んだタグは残ります。グリッドの上では、ファイルのタイルにまとめたクリップをサポートファイルとは別に数えます。
news-tidier-title = すっきりした画面
news-tidier-body = 上部バー、アセット詳細の下部、選択したアセットのバーがそれぞれ 1 行に収まり、残りは ⋯ の中にあります。プレビューは空の枠ではなく、アセットのサムネイルから開きます。
news-take-stacks-title = 1 つのファイルのクリップを 1 枚のタイルに
news-take-stacks-body = 1 つのファイルに多くのアニメーションクリップがある場合、一覧ではその数を示す 1 枚のタイルとして表示されます。クリップは名前で検索するか、詳細の「すべて表示」を選んでください。
news-model-fronts-title = モデルを正面から見る
news-model-fronts-body = ライブラリ上部のボタンで、すべてのモデルを正面に設定した側から表示します。向きが違うものがすぐ分かります。
news-hoardignore-title = パックからファイルを除外
news-hoardignore-body = パックのフォルダーに .gitignore と同じ書き方の .hoardignore ファイルを置くと、そこに挙げたファイルを Hoard はライブラリに含めません。ファイルはその場所に残ります。
observations-heading = 使って分かったこと
observations-what = エージェントや人がこのアセットを使って分かったことを、次の人のために残したものです。確かさは、同じことを言った数で分かります。
observations-everywhere = すべて
observations-agree = { $count } 件が同じ
observations-disagree = { $count } 件が異なる
observations-others = ほかの値: { $values }
observations-all = 全 { $count } 件
observations-retract = 取り消す
observations-retract-title = 取り消します。一覧には取り消し済みとして残り、分かっていることからは外れます
observations-retracted = 取り消し済み
observations-promote = フィールドにする
observations-promote-title = アセットの「{ $key }」フィールドをこの値にします
observations-promoted = { $key } を { $value } にしました
observations-load-failed = 分かったことを読み込めませんでした: { $error }
observations-failed = 変更できませんでした: { $error }
observations-evidence = 根拠:
error-observation-key = 観察にはキーが必要です（例:「pivot」「clearance_m」）。
error-observation-value = 観察には値が必要です（JSON で { $most } 文字まで）。
error-observation-not-found = このアセットに観察 { $id } はありません。
news-observations-title = エージェントが学んだことを覚えます
news-observations-body = エージェントがアセットを使って何かを知ったとき（ピボットの位置、必要な広さ、壁際に置く必要があることなど）、MCP で書き残せます。次のエージェントはそれをアセットと一緒に見られます。各アセットのページの「使って分かったこと」に一覧表示されます。
placement-heading = 配置
placement-what = どう置かれ、上に何を置けるか。シーンを組むエージェントのために形から割り出します。エージェントは観察として修正し、必要な周りの空きも書き残します。
placement-working = 計算中…
placement-failed = 置き方を割り出せませんでした: { $error }
placement-footprint = 接地面積
placement-contact = 床に触れる箇所: { $count }
placement-pivot = 原点は最も低い点から { $height } 上にあります
placement-clearance = 必要な空き
placement-side-front = 前
placement-side-back = 後ろ
placement-side-left = 左
placement-side-right = 右
placement-side-top = 上
placement-surfaces = 物を置ける面
placement-surface-size = { $width } × { $depth }
placement-surface-height = 高さ { $height }
placement-clear-above = 上に { $height } の空き
placement-open-above = 上は空いている
placement-not-usable = 何も置けない
placement-corrected = 修正済み
placement-none = 上向きの平らな面はありません。
news-placement-title = モデルが何の上に立ち、何がその上に立つか
news-placement-body = Hoard はシーンを組むエージェントのために、モデルの接地面積と、小さな物を置ける平らな面（高さ、使える大きさ、上の空き）を割り出します。MCP の get_placement と、モデルのページの「配置」で見られます。エージェントは観察として修正し、モデルに必要な空きも書き残します。
news-download-fold-title = ダウンロードボタンは最後に、折りたためるように
news-download-fold-body = アセットの詳細で、ダウンロードボタンはほかのすべての後、リストの最後に並ぶようになり、見出しまで折りたためます。折りたたんだままにしたかどうかは、このブラウザーが覚えています。
news-pieces-title = キットの各パーツが独立したモデルに
news-pieces-body = 小道具キットのように名前の付いた別々のパーツでできたモデルファイルは、各パーツを独立したモデルとして表示するようになりました。パーツごとに検索、描画、計測、ダウンロードができ、ファイルが変わるたびに切り出し直されます。
