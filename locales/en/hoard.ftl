# Hoard, in English: the source every other catalog translates. See docs/translations.md.


## Server errors

error-account-not-found = account not found
error-asset-gone = asset not found
error-asset-not-found = asset { $id } not found
error-blob-not-found = blob { $hash } not found
error-collection-not-found = collection { $id } not found
error-connection-not-found = connection not found
error-derivative-not-found = { $kind } derivative of { $id } not found
error-measured-no-object = This model has no piece named “{ $name }”. It has: { $names }
error-file-in-pack-not-found = { $path } in pack { $id } not found
error-site-not-a-page = only web pages open as pages
error-site-link-expired = this page’s address has run out; open the page again from Hoard
error-format-not-found = format { $file } not found
error-frame-sheet-aseprite-only = only Aseprite files have a frame sheet
error-frame-sheet-frames = this has one frame, or too many to lay out
error-location-not-found = location { $id } not found
error-maintenance-task-not-found = maintenance task { $id } not found
error-open-upload-not-found = open upload { $id } not found
error-original-not-found = original file of { $id } not found
error-pack-not-found = pack { $id } not found
error-preview-too-big = this image is too big to make a light preview of
error-project-not-found = project { $name } not found
error-saved-search-not-found = saved search { $id } not found
error-sign-in-first = sign in first (or send an access token)
error-those-assets-not-found = those assets not found
error-thumbnail-not-found = thumbnail for { $id } not found
error-token-not-found = token not found
error-upload-not-found = upload { $id } not found
error-pack-needs-name = a pack needs a name
error-no-library = there's no library location to store files in yet: add a managed one in Settings → Library locations
# $reason is why, in English from the system.
error-upload-failed = upload failed: { $reason }
error-upload-no-files = no files in upload
# Asking for a pack to be analyzed again with neither the rules nor the AI.
error-analyze-nothing-to-do = nothing to do: rules=false and LLM is off
error-too-many-assets = too many assets in one request
error-change-not-found = that change isn't in this asset's history
error-bulk-by-look = a search by look can't be edited all at once: select the assets instead
error-too-many-items = too many items in one request
error-not-a-hash = not a blake3 hex hash
error-merge-into-tag = into must be a tag
# A tag asked about isn't one: $text is what was given.
error-not-a-tag = "{ $text }" isn't a tag
error-not-a-character = only a character can be the one its skeleton's animations play on
# Putting a tag under a broader one would go round in a circle: $parent is already under $tag (or is it).
error-tag-parent-loop = { $parent } is already under { $tag }, so { $tag } can't go under it
error-nothing-to-merge = nothing to merge
error-selection-size = give between 1 and { $max } asset ids
error-collection-needs-name = a collection needs a name
error-collection-exists = there's already a collection called { $name }
error-collection-empty = collection { $name } is empty
error-song-not-found = song { $id } not found
error-song-not-a-part = { $id } isn't a sound that can be part of this song
error-song-two-packs = a song's parts must all be in one pack
error-song-too-few = a song needs at least two sounds
error-song-section = { $section } isn't a section of a song: use one of { $sections }
error-unit-not-found = unit { $id } not found
error-unit-gone = that unit no longer exists
error-unit-needs-name = a unit needs a name
error-unit-exists = there's already a unit called { $name }
# $name is the unit's name, $asset the name of the asset that's its main one now.
error-unit-main-taken = { $name } already has a main asset ({ $asset }): give that one another role first
# $format is a file format (png, glb…); $reason is why, often in English from the tool that converts.
error-conversion-failed = couldn't convert to { $format }: { $reason }
error-max-size = max must be a power of two from 64 to 16384
error-replace-ext = ext must be a short file extension
error-empty-file = empty file
error-imitation-silent = Nothing in the recording stands out from the background. Try again nearer the microphone.
error-replace-duplicate = the converted file duplicates one already in the pack; the package was merged into it
error-ai-address = The AI address should start with http:// or https://
# $provider is the hosted image search service (Voyage AI, Cohere, Jina AI).
error-hosted-key = Enter the API key for { $provider }
error-hosted-address = The image search service’s address should start with http:// or https://
error-local-llm-action = action is list, download or delete, and the last two need a model
error-role = A role is view, edit or admin
error-admin-only = only an admin can do this
error-view-only = this account can look but not change anything: an admin can change that in Settings → Account
error-portal-only = sign in to the portal to manage accounts and tokens
error-not-from-portal = this request didn't come from the Hoard portal
error-account-name = Choose a name of up to 64 characters
error-password-length = Use a password of at least { $min } characters
# The setup code a new server asks for before its first account.
error-too-many-codes = Too many wrong codes: wait { $seconds } seconds
error-already-set-up = There's already an account: sign in
error-too-many-tries = Too many wrong tries: wait { $seconds } seconds
# $reason is why, in English from the directory (LDAP) connection.
error-directory-unavailable = The directory couldn't check your password: { $reason }
error-password-elsewhere = Your password is kept by the directory or provider you sign in with
error-current-password = Your current password isn't right
error-account-source = An account signs in with Hoard (internal), a directory (ldap) or OAuth
error-account-exists = There's already an account with that name
error-own-role = Another admin can change your role
error-remove-self = You can't remove your own account while you're signed in to it
error-token-name = Name the token after what will use it, in up to 80 characters
error-token-role = A token can't do more than the account that makes it
error-wrong-setup-code = That isn't the setup code given to the server in HOARD_SETUP_CODE
error-wrong-password = That name and password don't match
error-folder-missing = { $path } isn't there (a disk that isn't mounted?)
error-s3-path = an S3 location looks like s3://bucket
error-s3-address = the S3 address must start with http:// or https://
# { $header } is the name of an extra S3 header the person typed, or what they typed before "=".
error-s3-header = an extra S3 header looks like Name=value, and "{ $header }" isn't one
# Saving a password or key in the desktop app, which keeps them in the system's keychain (Windows Credential Manager, the macOS keychain, the Secret Service on Linux).
error-keychain = couldn't keep it in the system's keychain: { $reason }
error-not-built = this copy of Hoard was built without { $feature }
error-openai-auth-unreachable = couldn't reach auth.openai.com
error-openai-unexpected = unexpected answer from OpenAI
# $status is an HTTP status (429, or 429 Too Many Requests); $reason is the start of what OpenAI answered.
error-openai-answered = OpenAI answered { $status }: { $reason }
error-chatgpt-id-token-not-jwt = the ID token isn't a JWT
error-chatgpt-id-token-issuer = the ID token is from { $issuer }, not { $expected }
error-chatgpt-id-token-audience = the ID token is for another app
error-chatgpt-id-token-expired = the ID token has expired
error-chatgpt-id-token-nonce = the ID token doesn't belong to this sign-in
# Signing in to ChatGPT: the address the browser ended up at, pasted into Settings.
error-chatgpt-no-state = the address has no state; copy the whole address
error-chatgpt-not-started = this sign-in wasn't started here, or it was started more than 15 minutes ago. Start it again from Settings.
error-chatgpt-canceled = the sign-in was canceled
error-chatgpt-refused = ChatGPT refused the sign-in: { $reason }
error-chatgpt-no-code = the address has no sign-in code; copy the whole address
error-chatgpt-other-registration = ChatGPT answered for a different registration of this server; start the sign-in again
error-chatgpt-other-registration-desktop = ChatGPT answered for a different copy of Hoard; start the sign-in again
error-chatgpt-not-registered = ChatGPT didn't finish registering Hoard; start the sign-in again
error-chatgpt-code-used = the sign-in code was already used or has expired; sign in again
# $code is OpenAI's error code (invalid_request…).
error-chatgpt-refused-code = ChatGPT refused the sign-in ({ $code })
error-chatgpt-no-id-token = ChatGPT sent no ID token
error-chatgpt-plan-not-allowed = Signed in, but using the plan wasn't allowed. Sign in again and allow it, or use an API key instead.
# $problem is a saved problem with the sign-in, such as error-chatgpt-plan-not-allowed.
error-chatgpt-problem = ChatGPT: { $problem }
error-chatgpt-not-signed-in = not signed in to ChatGPT; sign in from Settings → AI tagging
error-chatgpt-refresh-later = ChatGPT couldn't refresh the sign-in just now ({ $code }); it'll be tried again later
error-chatgpt-signed-out-problem = ChatGPT signed this server out ({ $code }). Sign in again to keep tagging with your plan.
error-chatgpt-signed-out-problem-desktop = ChatGPT signed Hoard out ({ $code }). Sign in again to keep tagging with your plan.
error-chatgpt-signed-out = ChatGPT signed this server out ({ $code }); sign in again from Settings → AI tagging
error-chatgpt-signed-out-desktop = ChatGPT signed Hoard out ({ $code }); sign in again from Settings → AI tagging
error-openai-api-unreachable = couldn't reach api.openai.com
error-openai-broke-off = the reply from OpenAI broke off
error-chatgpt-kept-refusing = OpenAI kept refusing the ChatGPT sign-in; sign in again from Settings → AI tagging
error-chatgpt-request-failed = the request failed
# $reason is OpenAI's code for why (max_output_tokens…).
error-chatgpt-cut-off = the reply was cut off ({ $reason })
error-chatgpt-cut-off-no-reason = the reply was cut off (no reason given)
error-openai-ended-early = the reply from OpenAI ended before it was complete
error-chatgpt-usage-limit = your ChatGPT plan's usage for Hoard has run out for now. See or change the limit at { $url }
error-chatgpt-not-eligible = this ChatGPT account or workspace can't use its plan in other apps. Use an API key instead.
error-chatgpt-usage-unavailable = ChatGPT couldn't check the plan's usage just now; it'll be tried again later
# $param is the part of the request OpenAI names, as it names it.
error-chatgpt-unsupported = ChatGPT plan usage doesn't support { $param } with this model
error-chatgpt-unsupported-images = ChatGPT plan usage doesn't support { $param } with this model; pick a model that takes images, or turn off sending thumbnails
error-chatgpt-unsupported-part = ChatGPT plan usage doesn't support part of the request with this model
error-chatgpt-port = port is the one the browser reaches Hoard on
error-chatgpt-paste-address = paste the whole address, starting with http://127.0.0.1
error-too-many-hashes = at most { $max } hashes at a time
# The pack or collection asked for credits that isn't there (a 404).
error-credits-pack = pack { $key }
error-credits-collection = collection { $key }
error-format-too-long = the format is too long
error-not-started = the server hasn't started
error-not-started-desktop = Hoard hasn't started
error-not-format-file = not a format's file: { $name }
error-format-name = the name needs a letter or digit from A to Z or 0 to 9
# $file is the example file's name.
error-format-miss-name = the format's files don't take { $file }
error-format-miss-store = the format doesn't take { $file } for the store's (see require)
error-format-miss-title = the format finds no title in { $file }
# $ext is a file extension (wav), $format the format asked for (mp3).
error-cant-download-as = .{ $ext } files can't be downloaded as { $format }
error-only-images-resize = only images can be resized
# Settings → Connection (HTTPS).
error-https-no-certificate = Paste or upload your certificate and its key first
error-https-no-cert-found = No certificate found: paste the text that starts with -----BEGIN CERTIFICATE-----
error-https-no-key-found = No private key found: paste the text that starts with -----BEGIN PRIVATE KEY-----
error-https-several-keys = There's more than one private key: paste only the one that goes with the certificate
error-https-key-password = The key is protected with a password: give it without one (openssl pkey -in key.pem -out plain.pem)
error-https-cert-not-pem = The certificate isn't valid PEM
error-https-key-not-pem = The private key isn't valid PEM
error-https-key-mismatch = The key doesn't belong to the certificate. If you gave a chain, put your server's certificate first
error-https-unusable = The certificate or key can't be used
# $date is a day, written 2026-11-14.
error-https-expired = This certificate expired on { $date }
error-https-not-yet-valid = This certificate isn't valid until { $date }
error-https-unreadable = That isn't a certificate Hoard can read
error-https-bad-name = “{ $name }” isn't an address a certificate can hold
error-https-test-timed-out = the test connection timed out
error-https-test-failed = the test connection failed
error-https-no-ca = Hoard hasn't made its certificate authority yet
error-https-unavailable = HTTPS isn't available on this server
# “My certificate” is the name of an option in Settings → Connection.
error-https-certificate-mode = A certificate goes with “My certificate”
error-https-test = The certificate didn't work in a test connection: { $reason }
error-nothing-to-retry = nothing there can be retried
# Testing the connection to an AI service at $url; $status is an HTTP status such as "401 Unauthorized".
error-ai-unreachable = couldn't reach { $url }
error-ai-key-refused = { $url } refused the API key ({ $status })
# $reason is the start of what the service answered.
error-ai-answered = { $url } answered { $status }: { $reason }
error-ai-not-json = { $url }/models didn't answer with JSON
# The local AI model server (llama.cpp); $reason is its own message, in English.
error-model-server-refused = the model server: { $reason }
error-no-model-server = no model server answers at { $url }
error-not-llama-router = { $url } isn't a llama.cpp server in router mode, so it can't download models
error-model-download = couldn't download { $model }: { $reason }
error-model-delete = couldn't delete { $model }: { $reason }
# $kind is what was asked for, in quotes.
error-unknown-kind = unknown asset kind { $kind }
error-watched-is-folder = a watched location is a folder on this server
# $reason is why, in English from the storage library.
error-cant-reach = can't reach { $path }: { $reason }
error-folder-full-path = give the folder's full path
error-cant-create = can't create { $path }
error-cant-write = can't write to { $path }
error-cant-read = can't read { $path }
# $name is the other location's name, in quotes.
error-overlaps-location = that overlaps the location { $name } ({ $path })
error-overlaps-data = that overlaps Hoard's data folder ({ $path })
error-overlaps-cache = that overlaps Hoard's cache folder ({ $path })
error-not-watched = { $name } isn't a watched folder
error-watched-no-kinds = a watched folder doesn't take new files, so it has no kinds to change
error-keep-catch-all = make another location the catch-all instead
error-location-holds-files = { $name } still holds files: move them to the other locations first (POST /api/admin/locations/{ $id }/empty)
error-location-unreachable = { $name } can't be reached, so Hoard can't tell whether it still holds files
error-relocate-running = files are already being moved between locations; try again when that's done
error-watched-not-moved = { $name } is a watched folder: Hoard doesn't move its files
error-no-other-location = there's no other library location to move the files to: add one first
error-full-path = give a full path
error-pick-folder = pick a folder
error-task-running = “{ $task }” is already running
error-job-cant-stop = “{ $job }” can't be stopped once it's started
error-job-not-found = that job isn't waiting or running any more
error-task-cant-stop = “{ $task }” can't be stopped partway
error-task-not-running = “{ $task }” isn't running
error-token-account-gone = this token's account is gone, so it has no favorites or searches
error-favorites-too-many = at most 10,000 at a time
error-saved-search-name = a saved search needs a name of at most 80 characters
error-saved-search-too-long = that search is too long to save
error-hoard-seen = the hoard can record at most 32 kinds of asset, each named in lowercase letters
error-news-seen = what’s new can record at most 256 things seen, each named in lowercase letters, digits and hyphens
# Settings → Textures. {"{"}name{"}"}, {"{"}map{"}"} and {"{"}size{"}"} are placeholders people type in the pattern: keep them as they are.
error-texture-pattern-map = The texture name pattern needs { "{" }map{ "}" }, or every map of a material would get the same name
error-texture-pattern-fields = The texture name pattern can use { "{" }name{ "}" }, { "{" }map{ "}" } and { "{" }size{ "}" }
error-texture-name-chars = Texture names can't have < > : " / \ | ? or *
# $role is the map type's name as given (base_color, normal…).
error-texture-map-type = There's no map type called { $role }
# $map is the map type in English, in lower case (color, normal, roughness…).
# Each kind of texture map, as it reads in the middle of the two messages after these.
server-role-base-color = color
server-role-normal = normal
server-role-normal-dx = normal (DirectX)
server-role-roughness = roughness
server-role-gloss = gloss
server-role-metalness = metalness
server-role-ao = ambient occlusion
server-role-orm = ORM
server-role-mra = MRA
server-role-rma = RMA
server-role-height = height
server-role-bump = bump
server-role-cavity = cavity
server-role-specular = specular
server-role-opacity = opacity
server-role-emissive = emissive
server-role-translucency = translucency
error-texture-suffix-missing = Give { $map } maps a suffix
error-texture-suffix-chars = The suffix for { $map } maps can't have < > : " / \ | ? or *
error-texture-ending-missing = Each ending of your own needs the ending to look for
error-texture-ending-chars = Endings of your own can't have < > : " / \ | ? or *
error-texture-ending-twice = { $ending } is in your endings twice
# Connecting an app (an MCP client) to Hoard: shown on the page the app opened. client_id, response_type=code, PKCE
# and S256 are OAuth's own words.
error-oauth-no-client-id = This link has no client_id.
error-oauth-unknown-app = This app isn't registered here (any more). Start connecting again from the app.
error-oauth-redirect = The app asked to be sent back to an address it didn't register.
error-oauth-response-type = Hoard only hands out sign-in codes (response_type=code).
error-oauth-pkce = The app has to use PKCE with S256 to sign in to Hoard.
error-light-preview-images = only images have a light preview
error-no-light-preview = no light preview: { $reason }
error-no-frame-sheet = no frame sheet: { $reason }
error-thumbnail-source = unknown thumbnail source: { $source }
error-thumbnail-too-big = that picture is too big for a thumbnail
error-thumbnail-models-only = only models take a thumbnail drawn by a browser
error-motion-2d-only = only 2D animations take a moving thumbnail recorded by a browser
error-not-a-picture = not a picture Hoard can read: { $reason }
error-project-name = a project needs a name of at most 200 characters
error-project-too-big = at most a million assets in one project
error-project-too-many-at-once = at most 100,000 at a time
error-server-name = Choose a name of up to { $max } characters, on one line
# $tool is a program's name (Blender, ffmpeg).
error-tool-setting = { $tool }: choose off, automatic, or give a path
error-ai-model = Choose the model the AI service should use
error-public-address = The public address should start with http:// or https://
error-update-hook-address = The address to call for updates should start with http:// or https://
error-update-hook-auth = The Authorization header can't contain line breaks or other control characters
error-no-soundfont = There's no SoundFont at { $path } on the server
error-no-soundfont-desktop = There's no SoundFont at { $path }
error-soundfont-bad = { $name } isn’t a SoundFont MIDI can play with: { $reason }
error-workers = Background workers: between 1 and { $max }
error-unreal-workers = Unreal conversions at once: between 1 and { $max }
error-workers-free-memory = Memory free for each further job: at most { $max }%
error-db-log-limit = Database log: at least { $min }, or 0 for never
# Refusing to resume paused background work. $free and $need are sizes such as "1.2 GB".
error-resume-low-disk = Only { $free } is free. Make at least { $need } of room, then resume.
# Refusing to resume because Hoard's cache is still at its limit. $used and $limit are sizes such as "101.2 GB".
error-resume-cache-full = Hoard's cache is still at its limit: { $used } of { $limit }. Raise the limit in Settings → Performance, or make room, then resume.
error-ai-batch = Assets per AI request: between 1 and 200
error-conversion-cache = Converted downloads: at least 100 MB
# $min is a size such as "5.0 GB".
error-cache-limit = Cache limit: at least { $min }
error-motion-fps = moving thumbnails play at 12, 24 or 30 frames a second
error-thumb-size = thumbnails are 128 or 256 pixels across
error-backup-keep = Scheduled backups: keep 1 to { $max }
error-backup-copy-to = Scheduled backups: { $path } isn’t a folder on the server (give its full path)
error-conversion-keep-days = Conversion rules: keep originals for 1 to { $max } days
error-conversion-target = Conversion rules: Hoard can’t convert files to { $format }
error-conversion-no-source = Conversion rules: each rule needs at least one format to convert
# $ext is a file extension, like obj; $format is what it would become, like glb.
error-conversion-source = Conversion rules: .{ $ext } files can’t be converted to { $format }
error-conversion-twice = Conversion rules: .{ $ext } is in two rules
error-conversion-cant-undo = This file wasn’t converted by a rule, or its original has been deleted.
error-conversion-path-taken = Another file is at { $path } now, so the original can’t go back there.
error-limits-zero = Limits can't be zero
error-settings-object = expected a JSON object of settings
# $reason is what was wrong, in English from the JSON reader.
error-bad-setting = bad setting: { $reason }
# Settings → Authentication. DN, StartTLS, LDAPS, PEM, client ID, claim and sub are the protocols' own words.
error-auth-default-role = The default role is view, edit or admin
error-auth-session-hours = Sessions last between 1 hour and a year
error-auth-settings = bad authentication settings: { $reason }
error-ldap-settings = bad LDAP settings: { $reason }
error-ldap-no-server = Add the directory server's address
error-ldap-base-dn = Say where people's entries are (the base DN)
error-ldap-username-attribute = Say which attribute holds the name people sign in with
error-ldap-bind-dn = Give the account that looks people up, or look them up anonymously
error-ldap-ca-cert = The certificate authority isn't a PEM certificate (-----BEGIN CERTIFICATE-----)
error-ldap-empty-server = A directory server's address is empty
error-ldap-server-form = { $server }: a directory server's address is host:port, ldap://… or ldaps://…
error-ldap-not-starttls = { $server }: that's LDAPS, not StartTLS
error-ldap-no-certificate = no certificate in it
error-ldap-password-again = Give the password of the account that looks people up again: the saved one is only sent to the servers it was given for
# $reasons lists each server with what went wrong, separated by semicolons.
error-ldap-unreachable = no directory server could be reached ({ $reasons })
error-ldap-no-anonymous = the directory doesn't allow looking people up anonymously ({ $reason })
error-ldap-bind-failed = the account that looks people up couldn't sign in ({ $reason })
# $base is where in the directory Hoard looked (a DN).
error-ldap-search = looking for { $name } under { $base }
error-ldap-group-search = looking for { $name }'s groups under { $base }
error-ldap-several = { $count } entries in the directory match { $name }: narrow the user filter
error-ldap-password-check = the directory wouldn't check { $name }'s password ({ $reason })
error-ldap-wrong-password = The directory doesn't know { $name } with that password
error-oauth-client-id = Give the client ID the provider made for Hoard
error-oauth-addresses = The authorization and token addresses should start with https://
error-oauth-userinfo-address = The user info address should start with https://
error-oauth-username-claim = Say which claim holds the person's name
error-oauth-secret-again = Give the client secret again: the saved one is only sent to the token address it was given for
error-oauth-issuer = The issuer should start with https://
error-oauth-discovery-unreachable = Couldn't reach { $url }: { $reason }
# $status is an HTTP status, like "404 Not Found".
error-oauth-discovery-status = { $url } answered { $status }
error-oauth-discovery-bad = { $url } isn't a discovery document
error-oauth-discovery-incomplete = { $url } doesn't name the authorization and token addresses
# Signing in through a directory or an OAuth provider: shown on the sign-in page.
error-signin-no-group = { $name } isn't in a group that may use Hoard
error-signin-other-source = There's already a Hoard account called { $name } that signs in another way
error-signin-other-subject = There's already a Hoard account called { $name } for someone else at the provider
error-signin-no-account = { $name } has no Hoard account yet: an admin can add it in Settings → Account
error-signin-bad-name = That name can't be a Hoard account (up to 64 characters)
error-oauth-off = Signing in with OAuth isn't turned on
error-oauth-bad-authorization-address = the authorization address isn't valid
error-oauth-refused = The provider didn't sign you in: { $reason }
error-oauth-no-code = The provider sent you back without a sign-in
error-oauth-expired = That sign-in took too long or was started elsewhere: try again
error-oauth-no-claim = The provider didn't say who you are (no { $claim } claim)
error-oauth-no-sub = The provider didn't say who you are (no sub or id claim)
error-oauth-token-unreachable = couldn't reach the provider's token address
error-oauth-token-refused = The provider wouldn't finish the sign-in: { $reason }
error-oauth-no-access-token = the provider sent no access token
error-oauth-userinfo-unreachable = couldn't reach the provider's user info address
error-oauth-userinfo-refused = The provider wouldn't say who signed in ({ $status })
error-oauth-userinfo-not-json = the provider's user info isn't JSON
# Store formats (Settings → Store formats): TOML that says how to read a store's metadata files. Words in code
# (name, files, require, [array]…) are the format's own keys and syntax: keep them as they are.
error-format-no-name = name is empty
error-format-no-files = files is empty: say which files the format reads, like ["*.json"]
error-format-empty-selector = empty
error-format-unopened-bracket = a closing bracket without an opening one
error-format-unclosed-bracket = a bracket isn't closed
error-format-empty-step-dots = an empty step (two dots in a row, or a dot at either end)
error-format-unclosed-except = !( isn't closed
error-format-unclosed-filter = [ isn't closed
# $rest and $step are parts of the selector, in quotes.
error-format-after-filters = { $rest } after { $step }'s key and filters
error-format-except-needs-glob = !(…) goes after a key with * in it
error-format-except-not-glob = !(…) goes after a key with * in it, not { $key }
error-format-empty-step = an empty step
error-format-not-a-filter = [{ $filter }] isn't a filter: use [], [key=value|other], [array], [string], [number], [bool] or [object]
error-format-filter-needs-value = [{ $filter }] needs a key and a value
error-store-search-empty = nothing to search for; type the pack's name
error-update-hook-not-set = set an address to call first
error-upload-stalled = upload of { $path } stalled; send that part again
error-upload-busy = { $path } is already being written
# $files lists up to 20 of the files, separated by commas.
error-upload-incomplete = { $count } files are incomplete, e.g. { $files }
error-upload-no-files-listed = no files
error-upload-not-part = { $path } is not part of upload { $id }, or the upload is closed
error-bad-path = bad path
# $offset is a position in bytes.
error-upload-part-offset = { $offset } isn't where a part of { $path } starts
error-upload-interrupted = upload interrupted: { $reason }
error-upload-part-long = part { $part } of { $path } is longer than { $len } bytes
error-upload-part-short = part { $part } of { $path }: got { $got } bytes, expected { $len }
error-upload-file-long = { $path } is larger than declared
error-upload-file-short = { $path }: got { $got } bytes, expected { $len }
error-upload-complete = upload is already complete
error-already-imported = already imported as "{ $name }"

## Server text

# Why a store listing found for a pack (Packs → Look up) is likely the one: where in the pack it was seen.
server-store-place-readme = README
server-store-place-folders = folders
# $place is server-store-place-readme, -folders, or a store's file as its format names it ("Sketchfab file").
server-store-why-linked = Linked in the pack's { $place }
server-store-why-same-title = Same title as the pack's { $place }
server-store-why-by = By { $author }, named in the pack's { $place }
# $count is how many the pack has.
server-store-why-meshes = About as many meshes as the pack ({ $count })
server-store-why-textures = About as many textures as the pack ({ $count })
server-chatgpt-revoke-failed = Signed out here, but OpenAI couldn't be told. To be sure, disconnect Hoard in ChatGPT Settings → Security and login → Sign in with ChatGPT.
# The page a browser lands on after signing in to ChatGPT.
server-chatgpt-signed-in-title = Signed in to ChatGPT
server-chatgpt-signed-in = Hoard is signed in. AI tagging can use your ChatGPT plan now.
server-chatgpt-signed-in-as = Hoard is signed in as { $email }. AI tagging can use your ChatGPT plan now.
server-chatgpt-not-finished-title = Sign-in not finished
server-chatgpt-other-computer = If you started the sign-in from Hoard on another computer, copy this page's address from the address bar and paste it into Hoard's Settings there.
server-back-to-settings = Back to Settings
# Settings → Issues: each kind of issue has a title, a line under it and, for some, a retry button.
server-issues-pack = Packs that couldn’t be added
server-issues-pack-blurb = Delete the pack and add it again, or open it to see what it has.
server-issues-damaged = Stored files that are damaged or gone
server-issues-damaged-blurb = Found by Check files for damage. Restore them from a backup or add their pack again, then run Check files for damage again.
server-issues-folder = Watched folders that can’t be read
server-issues-folder-blurb = Their packs are left as they are until the folder can be read again.
server-issues-missing = Watched packs whose folder is gone
server-issues-missing-blurb = Each pack is kept for 3 days in case its folder is only offline, then removed.
server-issues-job = Background jobs that failed
server-issues-job-blurb = Retrying runs the job again from the start.
server-issues-file = Files that couldn’t be opened
server-issues-file-blurb = Hoard couldn’t open or store them. A watched pack tries them again at its next scan; a file already in the library kept what it had before.
server-issues-unpack = Archives that couldn’t be unpacked
server-issues-unpack-blurb = Each is kept in its pack as a plain file, so nothing inside it is in the library.
server-issues-read = Files Hoard couldn’t make sense of
server-issues-read-blurb = They’re in the library, but without the facts, tags or thumbnail that reading them gives.
server-issues-render = Models the thumbnail renderer failed on
server-issues-render-blurb = They have no thumbnail. Opening one in the viewer may still work, and can save one.
server-issues-convert = Models Blender couldn’t convert
server-issues-convert-blurb = They have no GLB copy, so they can’t be shown in 3D.
server-issues-unreal = Unreal packages that couldn’t be converted
server-issues-unreal-blurb = The pack’s Unreal page has the rest of its packages.
server-issues-reformat = Files a conversion rule couldn’t convert
server-issues-reformat-blurb = They’re left as they were.
server-issues-materials = Packs whose materials couldn’t be worked out
server-issues-materials-blurb = Their textures are all there; they just aren’t grouped into materials.
server-issues-material-thumb = Materials without a thumbnail
server-issues-material-thumb-blurb = The material was found, but its preview couldn’t be drawn.
server-issues-store-files = Store files that couldn’t be read
server-issues-store-files-blurb = Files from the store a pack came from, such as a Megascans JSON, that name and tag it.
# What the retry buttons say.
server-issues-scan-again = Scan again
server-issues-retry = Retry
server-issues-reanalyze = Re-analyze pack
server-issues-convert-again = Convert again
server-issues-look-again = Look again
server-issues-read-again = Read again
server-issues-blob-missing = The stored file is gone.
server-issues-blob-damaged = The stored file doesn’t match what was stored: it’s damaged.
server-issues-folder-gone = The folder “{ $folder }” wasn’t found.
# Background jobs, as the activity list and Settings → Issues name them. $pack is a pack's name, or server-job-a-pack.
server-job-a-pack = a pack
server-job-ingest = Ingesting { $pack }
server-job-retag = Re-tagging { $pack }
server-job-llm-tag = Tagging { $pack } with AI
server-job-convert = Converting { $pack } with Blender
server-job-unreal = Converting Unreal packages in { $pack }
server-job-reformat = Converting files in { $pack } by the conversion rules
server-job-scan = Scanning a watched folder
server-job-relocate = Moving files between library locations
server-job-looks = Working out colors and looks
server-job-sounds = Listening to sounds
server-job-embed = Learning what pictures show
server-job-hear = Learning what sounds sound like
server-job-materials = Finding materials in { $pack }
server-job-songs = Finding songs in { $pack }
server-job-read-files = Reading the files of { $pack }
server-job-measure = Measuring the models in { $pack }
server-job-see-through = Redrawing the see-through pictures in { $pack }
server-job-placement = Working out where models stand
server-job-store-lookup = Looking up a store page
# Settings → Maintenance: each task's name and what it does.
server-maintenance-backup = Back up the database
server-maintenance-backup-blurb = A consistent copy of the database (packs, tags, notes, collections and Settings) in the backups folder next to it. The library's files aren't in it: they never change once stored, so any file sync backs them up.
server-maintenance-scrub = Check files for damage
server-maintenance-scrub-blurb = Reads every stored file back and checks it against its fingerprint, to catch files that have rotted or gone missing from a disk or NAS. Takes a while on a big library.
server-maintenance-reanalyze = Re-analyze every pack
server-maintenance-reanalyze-blurb = Reads every file again with this version of Hoard: thumbnails, previews, details and rule tags are made afresh. Your own edits stay; the AI isn't asked again.
server-maintenance-clear-cache = Clear cached conversions
server-maintenance-clear-cache-blurb = Drops the files kept from “Download as” conversions (they're made again when next asked for) and what interrupted work left behind.
server-maintenance-gc = Delete unused files
server-maintenance-gc-blurb = Deletes stored files nothing points at any more, such as the files of packs deleted for good.
# What came of calling the update address (Settings → Updates).
server-update-no-address = no address to call is set
server-update-no-answer = no answer within 30 seconds

## Settings: Appearance

appearance-language = Language
# The option that follows the browser; $name is the language that picks, in itself.
appearance-language-auto = Browser's ({ $name })
# Light or dark, as the top bar's switch picks: always light, always dark, or following the system.
appearance-scheme = Light or dark
appearance-scheme-system = System
appearance-size-section = Text and spacing
appearance-text-size = Text size
appearance-text-small = Small
appearance-text-normal = Normal
appearance-text-large = Large
# How much room there is around things in the library.
appearance-density = Spacing
appearance-density-comfortable = Comfortable
appearance-density-compact = Compact
appearance-tiles = Tiles
appearance-tiles-what = What each tile in the library shows besides its picture.
appearance-tile-names = Names
appearance-tile-details = Kind and size (pixels, length, triangles)
appearance-tile-badges = File type on the picture
appearance-tile-motion = Play animations while the pointer is over them
appearance-tile-motion-always = Keep animations playing all the time, not only under the pointer
appearance-top-bar = Top bar
# $keys is the command palette's shortcut, like Ctrl+K.
appearance-top-bar-what = Leave out what you don’t use. / still goes to the search box, and { $keys } still opens the command palette.
appearance-top-activity = Background work
appearance-top-theme = Light and dark switch
appearance-top-mic = Microphone in the search box, for finding sounds by making one
appearance-top-slash = The / hint in the search box
# $keys is the command palette's shortcut, like Ctrl+K.
appearance-top-palette = Command palette button ({ $keys })
appearance-news = What’s new
appearance-news-what = New things in Hoard get a glinting gold pip until you’ve seen them, and the top bar gathers them in one place. What you’ve seen follows your account.
appearance-news-point-out = Point out new things

## Root

# Shown instead of the portal when the server can't be reached; $error is what went wrong.
root-unreachable = Couldn’t reach the Hoard server: { $error }
root-unreachable-desktop = Hoard isn’t answering: { $error }
root-desktop-reopen = This window was signed out. Close Hoard and open it again to carry on.
root-try-again = Try again
# Fills “Loading { $what }…” and “Couldn’t load { $what }.” while a page's code downloads.
root-lazy-connect = the app connection
# The desktop app's own buttons for its window, at the top right where the system's would be (Windows' words).
window-minimize = Minimize
window-maximize = Maximize
window-restore = Restore
window-close = Close

## App: the library, its top bar and filters

# These fill “Loading { $what }…” and “Couldn’t load { $what }.” while a part of the page downloads.
app-lazy-settings = settings
app-lazy-archive = the archive
app-lazy-shortcuts = the shortcuts
app-lazy-setup = setup
app-lazy-explorer = the mesh explorer
app-lazy-palette = the command palette
app-lazy-bulk-edit = the bulk editor
app-lazy-news = what’s new
app-lazy-pack-details = the pack’s details
app-theme-system = Match system theme
app-theme-light = Light theme
app-theme-dark = Dark theme
# The color swatches in Filters, to find assets with much of that color.
app-color-red = Red
app-color-orange = Orange
app-color-yellow = Yellow
app-color-green = Green
app-color-teal = Teal
app-color-blue = Blue
app-color-purple = Purple
app-color-pink = Pink
app-color-brown = Brown
app-color-sand = Sand
app-color-gray = Gray
app-color-slate = Slate
app-color-black = Black
app-color-white = White
# A swatch's spoken label: $color is the color's name, $lower the same name in lowercase.
app-color-swatch = { $color }: assets with much { $lower } in them
app-color-any = Any color
app-color-pick = Pick any color
app-color = Color
app-music = Music
app-tempo = BPM
app-tempo-min = from
app-tempo-max = to
app-tempo-min-title = Music at this tempo or faster, in beats a minute (half or double counts too)
app-tempo-max-title = Music at this tempo or slower, in beats a minute
app-key = Key
app-key-any = Any key
app-key-major = Major
app-key-minor = Minor
app-key-mix = And keys that mix with it
app-key-mix-title = Its relative major or minor and the keys a fifth either side, which DJs mix with it
# Finding sounds by a word that imitates them ("whooom", "pew"), written in the search field while searching sounds,
# or by a noise made into its microphone.
# Examples of imitation words; the reading is of English-style spelling, so keep them as they are.
app-imitation-placeholder = whooom, pew, krssh
app-imitation-title = Write the noise a sound makes the way you'd spell it: sounds shaped like it come first
app-imitation-record = Make the noise into the microphone: sounds shaped like it come first
app-imitation-stop = Stop recording
# The search field's hint while it's searching by a noise made into the microphone.
app-imitation-heard = Your noise
app-imitation-mic-failed = Couldn't record from the microphone: { $error }
app-retry = Retry
app-undo = Undo
app-search-failed = Search failed: { $error }
app-unreachable = Couldn't reach the server: { $error }
app-unreachable-desktop = Hoard isn't answering: { $error }
# Forgetting a project that `hoard sync` reported; $count is how many of its assets it listed.
app-forget-project-title = Forget { $name }?
app-forget-project-body = Hoard stops listing it where its { $count } assets are used, until its next hoard sync tells it again. Nothing in the project changes.
app-forget-project-confirm = Forget it
app-forget-project-failed = Couldn't forget { $name }: { $error }
app-forget-project-label = Forget the project { $name }
app-forget-project = Forget this project
# Parts of the name suggested for a saved search, joined with " · ". $name is the asset the search looks like.
app-save-name-like = like { $name }
app-save-name-favorites = favorites
app-search-saved = Saved “{ $name }”: it's in Filters, under Yours
app-search-updated = Updated “{ $name }”
# The first sort option, named after how results are ranked.
app-rank-alike = Most alike
app-rank-color = Most of the color
app-rank-match = Best match
app-rank-imitation = Sounds most like it
app-sort = Sort
app-sort-name = Name
# Sort options: when each asset came into the library, and when it last changed (its file, name, tags or
# description, by a person or by Hoard).
app-sort-created = Created
app-sort-updated = Updated
app-sort-size = Size
app-sort-rating = Rating
# The button beside the sort that turns the order round, named for the way it goes now.
app-sort-newest-first = Newest first
app-sort-oldest-first = Oldest first
app-sort-a-to-z = A to Z
app-sort-z-to-a = Z to A
app-sort-largest-first = Largest first
app-sort-smallest-first = Smallest first
app-sort-best-rated-first = Best rated first
app-sort-lowest-rated-first = Lowest rated first
app-collection-added =
    Added { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    } to { $name }
app-collection-add-failed = Couldn't add to the collection: { $error }
app-collection-removed = Removed { $count } from { $name }
app-collection-remove-failed = Couldn't remove from the collection: { $error }
app-unit-added =
    Added { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    } to { $name }
app-unit-removed = Took { $count } out of { $name }
app-unit-made =
    Made the unit { $name } of { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    }
# Button on the toast after adding to a unit: shows the unit.
app-unit-show = Show
# Headings of the tag groups in Filters, one per kind of tag.
app-ns-subject = Subject
app-ns-style = Style
app-ns-theme = Theme
app-ns-material = Material
app-ns-map = PBR map
app-ns-color = Color
app-ns-mood = Mood
app-ns-genre = Genre
app-ns-license = License
app-ns-res = Resolution
app-ns-duration = Length
app-ns-poly = Poly count
app-ns-format = Format
app-ns-weight = Weight
app-ns-tech = Technical
app-ns-blender = Blender version
app-ns-depth = Bit depth
app-ns-ucs = Sound category (UCS)
app-ns-bpm = Tempo
app-ns-root = Root note
app-ns-level = Loudness
app-ns-ue = Unreal class
app-ns-engine = Engine
app-ns-extracted = Recovered source
app-ns-script = Writing system
app-bulk-failed =
    Couldn't change { $count ->
        [one] that asset
       *[other] those { $count } assets
    }: { $error }
# Copying the tags of the asset with the keyboard on it (C), to paste onto others (V).
app-tags-copied =
    { $count ->
        [one] Copied { $count } tag
       *[other] Copied { $count } tags
    }
app-tags-copy-none = { $name } has no tags to copy
# Pasting (V) with nothing copied, or with copied text that isn't a list of tags.
app-tags-paste-none = No tags copied. Press C on an asset to copy its tags.
# Pasting tags that every one of the assets already has.
app-tags-paste-had =
    { $count ->
        [one] It already has those tags
       *[other] All { $count } already have those tags
    }
# After pasting: $count tags were added to $assets assets.
app-tags-pasted =
    { $assets ->
        [one]
            { $count ->
                [one] Added { $count } tag
               *[other] Added { $count } tags
            }
       *[other]
            { $count ->
                [one] Added { $count } tag to { $assets } assets
               *[other] Added { $count } tags to { $assets } assets
            }
    }
# $tag is the tag taken off or added.
app-bulk-untagged =
    Took { $tag } off { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    }
app-bulk-tagged =
    Tagged { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    } with { $tag }
app-bulk-review = Mark reviewed
app-bulk-review-title = Mark the selected assets as gone over: rules and the AI leave their tags alone after this
app-bulk-unreview = Mark not reviewed
app-bulk-unreview-title = Take the reviewed mark off the selected assets
app-bulk-reviewed =
    Marked { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    } reviewed
app-bulk-unreviewed =
    Took the reviewed mark off { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    }
app-bulk-accept = Keep guessed tags
app-bulk-accept-title = Keep every tag the rules and the AI put on the selected assets as your own
app-bulk-accepted =
    Kept the guessed tags on { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    }
app-credits-failed = Couldn't make the credits: { $error }
app-archived-assets =
    Archived { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    }
app-archived-one = Archived { $name }
app-open-failed = Couldn't open that asset: { $error }
# Names a filter shows when the address doesn't say which pack, collection or asset it is.
app-unnamed-pack = pack
app-unnamed-collection = collection
app-unnamed-unit = unit
app-unnamed-asset = asset
# Tooltip on the logo; $version is the server's version.
app-home-version = Hoard { $version } — back to the library
app-home = Back to the library
app-search-label = Search assets
app-search-placeholder = Search names, paths, tags
# The search box's tooltip: what can be typed in it besides words. Keep the examples (rock, stone, moss, "dry moss") in
# the language, and keep the `or`, the minus and the quotes as they are: the search reads those.
app-search-syntax-title = rock or stone: either · -moss: leave it out · "dry moss": those words together · pack:woods: in a pack's name
app-alt-leave-out = Alt-click to leave it out
app-views = Views
app-library = Library
app-packs = Packs
# How many packs are being imported or analyzed.
app-packs-working = { $count } working
# The update button's tooltip: $version is the new release, $current the one this server runs.
app-update-title = Hoard { $version } is out (this server runs { $current }). Pull the new image or binary and restart; the database upgrades itself.
# Before the new version's number on the update button.
app-update = Update
app-theme = Theme
app-sign-in = Sign in
# $contents is what's archived, like "2 packs and 5 assets".
app-archive-title = Archive: { $contents }
app-archive = Archive
app-settings = Settings
# $keys is the shortcut, like Ctrl+K.
app-palette-title = Command palette ({ $keys })
app-import-folder = Import folder
app-add-files = Add files
# The add files button on narrow screens.
app-add-files-short = Add
# The arrow beside Add files, opening the other ways to add (importing a folder).
app-add-more = More ways to add
# A phone's top bar menu, holding what's new, Settings, the archive and signing in.
app-more = More
# Asked when a dropped folder holds several packs. The folder's name goes between app-split-before and app-split-after.
app-split-label = How to import this folder
app-split-before = { "" }
app-split-after = { " " }contains { $count } folders or archives.
app-split-each = Import each as its own pack ({ $count })
app-split-one = Import as one pack
app-cancel = Cancel
app-filters = Filters
app-done = Done
# Filters only for you: your favorites and saved searches.
app-yours = Yours
app-favorites = Favorites
app-needs-review = Needs review
app-needs-review-title = Only assets nobody has gone over yet (goes with the other filters)
# A filter in the Filters column: only assets with at least as many stars as the one picked beside it.
app-rated = Rated
# Each of the five stars beside Rated, and what picking it keeps.
app-rated-min =
    { $count ->
        [one] { $count } star or more
       *[other] { $count } stars or more
    }
# The star picked now, which picked again shows assets of any rating.
app-rated-any = Click again to show every rating
app-forget-search-label = Forget the saved search { $name }
app-forget-search = Forget this search
# Beside each saved search in Filters: a house mark that makes it what the library opens to (only one is), and renaming it.
app-default-search-title = Open the library to this search
app-default-search-on-title = The library opens to this search. Click to stop it.
app-default-search-label = Open the library to { $name }
app-rename-search = Rename
app-rename-search-label = New name for { $name }
app-projects-title = Projects that hoard sync from here, with what their last sync had
app-projects = Projects
# $when is how long ago, like "yesterday" or "3 days ago"; $who is who synced.
app-project-synced = Synced { $when }
app-project-synced-by = Synced { $when } by { $who }
app-collections = Collections
# A unit is one named thing (a character, a prop) and the assets that make it up.
app-units = Units
app-units-title = Characters and props, each with the assets that make it up
app-no-filters = No filters for this search.
app-kind = Kind
# Shows the rest of a long tag group.
app-facets-more = { $count } more
app-facets-fewer = fewer
app-searching = Searching…
# Read out by screen readers while the first results load.
app-searching-live = Searching
app-asset-count =
    { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    }
app-clear-all = Clear all
app-save-name-label = Name for this search
app-save-name-placeholder = Name it
app-save = Save
app-save-search-title = Keep this search in Filters, under Yours
app-save-search = Save search
# Beside Save search, after a saved search was chosen and then changed: keep the changes in that saved search instead.
# Save search then reads "Save as new".
app-update-search = Update “{ $name }”
app-update-search-title = Keep what's chosen now in this saved search
app-save-search-new = Save as new
app-select-title = Pick several assets to tag, categorize, collect, download or archive together (X, or Ctrl-click)
app-select = Select
# A small cube button beside Select, shown when the results hold 3D models: opens them all in a 3D space to fly around.
app-explore-title = Explore these models in 3D
# A small button beside it, shown when the results hold 3D models: tiles show each model's flat front view.
app-fronts-title = Show models from the front, to spot ones facing the wrong way
app-tile-size = Tile size
app-supporting-title = glTF buffers, material libraries, the maps of materials, materials only one model wears and the store files describing models. They come along when you download what uses them. A sprite sheet’s pages, and its sprites the pack has as separate images too, are shown with the sheet. An asset the pack has in several formats is shown once, in the format Hoard reads best.
app-supporting-hidden =
    { $count } supporting { $count ->
        [one] file
       *[other] files
    } hidden
# Above the grid while browsing: a file holding many animation clips shows as one tile, and this says how many more
# clips are stacked on such tiles. It may be followed by the supporting-files count and the Show button.
app-takes-stacked =
    { $count } more { $count ->
        [one] clip
       *[other] clips
    } stacked on their files
app-takes-title = A file holding many animation clips shows as one tile, which says how many there are. Show lists every clip on its own; searching for a clip’s name finds it either way.
app-supporting-show = Show
app-supporting-shown = Including supporting files
app-supporting-hide = Hide
# Browsing a pack as the folders it had on disk: the toggle, its tooltip, and the label of the folder path above the grid.
app-folders = Folders
app-folders-title = See the pack as it was on disk, a folder at a time
app-folders-label = Folders of the pack
app-welcome-title = Drop an asset pack anywhere on this page
# The welcome text is app-welcome-before, a search example, app-welcome-or, another example and app-welcome-after.
app-welcome-before = Zips, tarballs, folders or loose files all work. Hoard unpacks them, stores every file once by its hash, reads sizes, lengths and poly counts, and tags everything so you can search for things like{ " " }
# Example searches. Tags are in English, so keep searches that find something.
app-welcome-example-1 = grass footsteps
app-welcome-example-2 = pbr stone
app-welcome-or = { " " }or{ " " }
app-welcome-after = .
app-welcome-import-folder = Import a folder
app-welcome-choose-files = Choose files
# $name is the asset others were compared with.
app-none-similar = Nothing else looks much like { $name } yet.
app-none = Nothing matches.
app-none-query = Nothing matches “{ $query }”.
# $word is what was typed in the Sounds like box.
app-none-imitation = No measured sound is shaped much like “{ $word }” yet.
app-none-heard = No measured sound is shaped much like your noise yet.
app-none-filters = Nothing matches with these filters.
app-none-query-filters = Nothing matches “{ $query }” with these filters.
app-clear-search-filters = Clear search and filters
app-loading-more = Loading more
app-keys-hint = Arrow keys move, Enter opens, Space plays a sound, X or Ctrl-click selects several (long-press on touch).
app-resize-label = Resize the details panel
app-resize-title = Drag to resize · double-click for the width that fits
# The bar shown while picking several assets.
app-selected-label = Selected assets
app-selected = { $count } selected
# The button on the bar of picked assets that opens the editor for all of them at once.
app-edit-selected = Edit…
app-edit-selected-title = Change the tags and fields of all of them (E)
# Every match of the search is picked, including those not loaded yet.
app-selected-all =
    { $count ->
        [one] { $count } match selected
       *[other] All { $count } matches selected
    }
app-pick-assets = Pick assets
app-download-zip = Download zip
app-credits-title = CREDITS.md for the packs these come from: who made them, their licenses and the credit lines they ask for
app-credits = Credits
app-prefer-sources-title = Unreal SoundWaves and textures whose original file Hoard recovered
# $count is how many of the selected assets have a recovered file.
app-prefer-sources = Recovered WAV/PNG instead of .uasset ({ $count })
# The panel that lists the selected assets and offers to download them together.
bag-clear = Clear the selection
bag-glb-heading = Models as GLB
bag-glb-text =
    Every model as a .glb file standing Y up and facing forward, its textures as separate files in a textures folder
    the models share. Everything else goes in as it is.
bag-glb-download = Download GLB zip
bag-plain-heading = Files as they are
bag-plain-text = Each file as it was imported, with what it needs, in a folder for each pack.
bag-remove = Take { $name } out of the selection
# $count is how many more are selected than the list shows.
bag-more = and { $count } more
app-bulk-tag-label = A tag to add to, or take off, the selected assets
app-bulk-tag-placeholder = Tag
app-bulk-tag-add-title = Add this tag to every selected asset
app-bulk-tag-add = Add
app-bulk-tag-remove-title = Take this tag off every selected asset
app-bulk-tag-remove = Remove
app-remove-from-collection = Remove from { $name }
app-make-song = Group as a song
app-make-song-title = One song from these sounds, each a part of it; pick a song too and the rest go into it
app-make-unit = Make a unit from selection
app-make-unit-title = A unit named after the first model picked, which is its main asset; the rest go in by kind
app-remove-from-unit = Take out of { $name }
app-unfavorite = Unfavorite
app-favorite = Favorite
app-select-all = Select all { $count }
# Picks every match of the search, including those not loaded yet, to edit them all.
app-select-matching =
    { $count ->
        [one] Select the { $count } match
       *[other] Select all { $count } matches
    }
# The dialog that edits many picked assets at once (E). Its heading.
bulk-edit-title =
    { $count ->
        [one] Edit { $count } asset
       *[other] Edit { $count } assets
    }
# Its heading when editing every match of a search.
bulk-edit-title-all =
    { $count ->
        [one] Edit { $count } match
       *[other] Edit all { $count } matches
    }
bulk-edit-close = Close
bulk-edit-tags = Tags
bulk-edit-tag-add = Add a tag to all of them
# Beside a tag: how many of the assets being edited have it, e.g. "3 of 12".
bulk-edit-tag-count = { $have } of { $count }
bulk-edit-untick = Untick all
bulk-edit-untick-title = Take every tag off, then tick the ones to keep
# Editing every match of a search: the tags listed are only the most used among them.
bulk-edit-tags-most-used = The most used tags among them
# In a field whose value differs between the assets: each keeps its own unless something is typed.
bulk-edit-mixed = Mixed, left as is
# In a field when editing every match of a search: each keeps its own unless something is typed.
bulk-edit-keep = Left as is
# In a field that was emptied: saving clears it on all of them.
bulk-edit-cleared = Cleared on all
bulk-edit-reset = Put back as it was
bulk-edit-all-note = This changes every match, including ones not loaded yet, and can't be undone in one step.
bulk-edit-save =
    { $count ->
        [one] Save { $count } change
       *[other] Save { $count } changes
    }
bulk-edit-nothing = Nothing changed
bulk-edit-saved =
    { $count ->
        [one] Updated { $count } asset
       *[other] Updated { $count } assets
    }
app-archive-selected-title = Out of search until they're restored or deleted for good, from the Archive
# Over the page while files are dragged onto it; $count is 2 or more.
app-drop-items = Drop { $count } items to add them
app-drop = Drop to add to the hoard
app-drop-hint = Each top-level file or folder becomes its own pack. Gigabytes are fine; big files resume if the connection drops.

## Command palette (CommandPalette.vue, with its commands from App.vue)

# Group headings. Go to, Actions and Theme are listed before anything is typed.
palette-group-go-to = Go to
palette-group-actions = Actions
palette-group-theme = Theme
palette-group-news = What’s new
palette-news-show = Show what’s new
palette-news-mark-all = Mark everything new as seen
# Extra words the What's new commands are found by; not shown.
palette-news-keywords = new news changes features release seen
palette-group-kinds = Kinds
palette-group-packs = Packs
palette-group-collections = Collections
palette-group-units = Units
palette-group-projects = Projects
palette-group-saved = Saved searches
palette-group-assets = Assets
# Shown beside the theme in use.
palette-hint-current = current
# The *-keywords messages are extra words, separated by spaces, that find a command without being shown. Words in
# the reader's language help most; English ones may be kept as well.
palette-library = Library
palette-library-keywords = assets grid home
palette-favorites = Favorites
palette-favorites-keywords = starred stars liked
palette-packs = Packs
palette-archive = Archive
palette-archive-keywords = trash recycle bin deleted restore
palette-stats = Library stats
palette-stats-keywords = statistics numbers size disk space count
palette-copies = Near copies
palette-copies-keywords = duplicates same similar resized converted wasted space dedupe
palette-search = Search
palette-add-files = Add files…
palette-add-files-keywords = upload import
palette-import-folder = Import a folder…
palette-import-folder-keywords = upload pack
# $count is how many assets are shown.
palette-select-all = Select all { $count } shown
palette-select-all-keywords = check
palette-select-several = Select several…
palette-select-several-keywords = bulk multiple tag archive
palette-archive-selected = Archive the { $count } selected
palette-archive-selected-keywords = delete remove trash
palette-edit-selected = Edit the { $count } selected
# Words that find the action above when typed into the command palette.
palette-edit-selected-keywords = bulk change tags category license rating
palette-paste-tags =
    { $count ->
        [one] Paste the copied tags onto the selected asset
       *[other] Paste the copied tags onto the { $count } selected
    }
palette-clear-selection = Clear the selection
palette-clear-filters = Clear filters
palette-clear-filters-keywords = reset
palette-hide-supporting = Hide supporting files
palette-show-supporting = Show supporting files
palette-supporting-keywords = normal maps roughness masks
palette-account = Account and access tokens
palette-account-keywords = password login user token api
# $name is the signed-in account's name.
palette-sign-out = Sign out ({ $name })
palette-sign-out-keywords = log out logout
palette-sign-in = Sign in
palette-sign-in-keywords = log in login account password
palette-settings = Settings
palette-settings-keywords = blender ffmpeg llm ai tagging unreal admin tools preferences
palette-shortcuts = Keyboard shortcuts
palette-shortcuts-keywords = help keys
palette-theme-keywords = theme appearance mode
# Followed by the theme's description, to search on.
palette-theme-variant-keywords = appearance color
# $name is the theme's name, like Slate.
palette-light-theme = Light theme: { $name }
palette-dark-theme = Dark theme: { $name }
# $kind is a kind of asset in lowercase, like "textures".
palette-kind-all = All kinds (stop showing only { $kind })
palette-kind-only = Only { $kind }
palette-title = Command palette
palette-placeholder = Search assets, go to a pack, run a command…
palette-results = Results
palette-searching = Searching…
palette-no-match = Nothing matches “{ $query }”
# The footer: after the arrow keys, after Enter, after ?.
palette-foot-move = move
palette-foot-run = run
palette-foot-shortcuts = all shortcuts

## Keyboard shortcuts (ShortcutsDialog.vue)

shortcuts-title = Keyboard shortcuts
shortcuts-close = Close
shortcuts-anywhere = Anywhere
shortcuts-palette = Command palette: search, jump, run
shortcuts-search = Search
shortcuts-this-list = This list
shortcuts-escape = Close, clear the selection, or close the details
shortcuts-library = Library
shortcuts-move = Move between tiles (or J and K)
shortcuts-open = Open the details
shortcuts-play-sound = Play or stop a sound
shortcuts-select = Select or deselect
shortcuts-favorite = Add to or take out of your favorites
shortcuts-reviewed = Mark as reviewed, or not
shortcuts-tag = Add a tag
shortcuts-edit = Edit what's selected
shortcuts-copy-tags = Copy its tags
shortcuts-paste-tags = Paste copied tags onto what's selected
# Shown as a key after Shift: Shift-click.
shortcuts-key-click = click
shortcuts-select-range = Select a range
shortcuts-select-all = Select everything shown
shortcuts-sound-player = Sound player
shortcuts-play-pause = Play or pause
shortcuts-skip = Skip back or ahead
shortcuts-start-end = Start or end
shortcuts-image-inspector = Image inspector
shortcuts-zoom = Zoom in or out
shortcuts-fit = Fit to the window
shortcuts-actual-pixels = Actual pixels
shortcuts-tile = Tile 3×3 to check the seams
shortcuts-background = Next background
shortcuts-channel = Show one channel

## KindChips.vue

kinds-group = Asset kinds

## TagChip.vue

# A tag's tooltip when it's too long to show whole: the tag, then who gave it (one of the tag-source- messages).
tag-title-with-source = { $tag } ({ $source })
tag-source-human = added by a person
tag-source-rule = from the offline tagger
tag-source-meta = measured from the file
tag-source-ai = suggested by AI
tag-remove = Remove tag { $tag }
tag-accept = Keep tag { $tag }
tag-accept-title = Keep this guess as your own tag
tag-reject-title = Remove it; the tagger won't put it back
# In the list offered while typing a tag: before a tag nobody has used yet, which adding will create.
tag-suggest-new = New tag
# Heading over tags in use that look like the new one typed (a plural, another spelling, a typo).
tag-suggest-near = Did you mean
# After a tag offered because what was typed is an old name that was merged into it.
tag-suggest-alias = was { $alias }

## ActivityIndicator.vue

activity-label-idle = Background activity: idle
activity-label-running = Background activity: { $running } running
activity-label-queued = Background activity: { $running } running, { $queued } queued
activity-title = Background activity
activity-unreachable = Can't reach the server
activity-unreachable-desktop = Hoard isn't answering
activity-empty = Nothing running. Imports, tagging, conversions and zip downloads show up here while they work.
activity-queued = queued
activity-stop = Stop “{ $what }”
activity-stop-tagging = Stop all AI tagging ({ $count })
# How long a job has been running.
activity-seconds = { $s } s
activity-minutes = { $min } min
activity-hours = { $h } h { $min } min
# A job's progress.
activity-percent = { $pct }%

## AssetTile.vue

# A model's triangle count, under its tile.
tile-triangles = { $count } tris
# A tile standing for every clip of a file that holds many (always two or more), under its name.
tile-takes = { $count } clips
# Screen-reader name of a tile: the asset's name, its category (or kind) and, in the next one, its size or length.
tile-label = { $name }, { $category }
tile-label-detail = { $name }, { $category }, { $detail }
# A song that comes in several files (always two or more): how many, under its tile.
tile-parts = { $count } parts
tile-play = Play { $name }
tile-pause = Pause { $name }
tile-favorite = Favorite { $name }
tile-in-favorites = In your favorites
tile-add-favorite = Add to your favorites (F)
tile-more-like = More like { $name }
tile-more-like-this = More like this
tile-select = Select { $name }

## CollectionPicker.vue

collections-add = Add to collection
collections-menu = Collections
collections-find-label = Find or create a collection
collections-find-placeholder = Find or name a new collection
collections-create = Create
collections-empty = No collections yet. Type a name to start one.
units-add = Add to unit
units-menu = Units
# Before the menu of roles: the role an asset goes into a unit as.
units-role-label = As
units-skin-label = Which skin or variant
units-skin-placeholder = Label (red, winter…)
units-find-label = Find or name a unit
units-find-placeholder = Find or name a new unit
units-create = Create
units-empty = No units yet. Type a name to start one.
# What an asset is to a unit (a character, a prop) it's in.
unit-role-main = Main
unit-role-look = Look
unit-role-rig = Rig
unit-role-animation = Animation
unit-role-part = Part
unit-role-skin = Skin
unit-role-variant = Variant
unit-role-sound = Sound
unit-role-extra = Extra
unit-load-failed = Couldn't load the unit: { $error }
unit-change-failed = Couldn't change the unit: { $error }
# $asset is an asset's name, $name the unit's.
unit-member-removed = Took { $asset } out of { $name }
unit-member-remove = Take { $asset } out of { $name }
unit-member-archived = In the archive: left out of searches until it's restored
unit-rename-label = Unit name
unit-rename = Rename
unit-delete = Delete unit
unit-delete-title = Delete the unit { $name }?
unit-delete-body =
    { $count ->
        [one] Its asset stays in the library.
       *[other] Its { $count } assets stay in the library.
    }
unit-deleted = Deleted the unit { $name }
unit-count =
    { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    }
unit-empty = Nothing in this unit yet. Add assets to it from their details, each with its role.

## FolderPicker.vue

folders-list = Folders
folders-close = Close
folders-browse = Browse…
folders-up-title = Up one folder
# Button that goes to the parent folder.
folders-up = Up
# Shown as the path at the top of the server's folders, above its drives.
folders-this-computer = This computer
folders-none = No folders in here.

## LocationForm.vue

locations-mode-question = What should Hoard do with this folder?
locations-mode-managed = Claim it: Hoard keeps my packs here
locations-mode-managed-hint = Packs you upload or import are copied in, and Hoard keeps them in order. The folder is Hoard’s now, so leave its contents alone.
locations-mode-watched = Watch it: my packs are already here
locations-mode-watched-hint = Each folder inside it becomes a pack. Hoard reads the files where they are and never changes, moves or deletes them, and picks up new folders as they appear.
locations-folder-desktop = Folder
locations-folder-placeholder = The folder your packs are in
locations-folder-hint-managed = Hoard creates it if it isn't there. In Docker, this is a folder you've mounted into the container.
locations-folder-hint-managed-desktop = Hoard creates it if it isn't there.
locations-folder-hint-watched = In Docker, mount the folder into the container first (read-only is fine), then pick it here.
locations-folder-hint-watched-desktop = Hoard only reads it: nothing in it is changed.
locations-name = Name
# Example names for a new location, shown grayed out in its name field.
locations-name-placeholder-managed = Library
locations-name-placeholder-watched = My packs
locations-files = Files that go here
locations-catch-all = Also everything no other location takes
locations-kinds-hint = A new pack's files go to the location that ticks their kind. The rest go to the catch-all.
locations-files-all = All of them, for now. Add more locations later from Settings to send some kinds (music, say) to another disk.
locations-first-watched-note = Uploading needs a library Hoard keeps. You can add one later from Settings → Library locations.
locations-checking = Checking the folder…
locations-add = Add location
locations-cancel = Cancel

## LocationsPanel.vue

# An error toast: $what is one of the -failed messages below, $error is the server's reason.
locations-failed = { $what }: { $error }
locations-load-failed = Couldn't load the library locations
# What a location takes: $kinds is a comma-separated list of asset kinds.
locations-takes-and-rest = { $kinds }, and everything else
locations-takes-rest = Everything the others don’t take
locations-takes-everything = Everything
locations-takes-nothing = Nothing yet
locations-save-failed = Couldn't save the location
locations-unwatch-title = Stop watching { $name }?
locations-unwatch-body =
    Its { $count ->
        [one] { $count } pack
       *[other] { $count } packs
    } leave the hoard, with their tags and notes. The files in the folder aren't touched.
locations-unwatch-body-empty = The files in the folder aren't touched.
locations-unwatch = Stop watching
locations-remove-title = Remove { $name }?
locations-remove-body = Any files in it move to the other locations first, by kind; it goes once it’s empty. Nothing is lost.
locations-remove-body-only = If it holds files, add another location for them to move to first.
locations-remove = Remove
locations-removed = Removed { $name }
locations-emptying = Moving the files out of { $name }; it's removed when that's done
locations-offline-title = { $name } can't be reached
locations-offline-body = Its files can’t be moved out while it’s offline. Remove it anyway? Any files still on it will show as missing.
locations-remove-anyway = Remove anyway
locations-remove-failed = Couldn't remove { $name }
locations-rebalancing = Moving stored files to the locations that take their kind
locations-rebalance-failed = Couldn't move the files
locations-scanned-never = not scanned yet
locations-scanned-now = scanned just now
locations-scanned-minutes = scanned { $mins } min ago
locations-scanned-hours = scanned { $hours } h ago
# $date is a short month and day.
locations-scanned-date = scanned { $date }
locations-scan-failed = Couldn't scan { $name }
locations-watching = Watching { $name }
locations-added = Added { $name }
locations-loading = Loading…
locations-managed-title = Libraries Hoard keeps
locations-watched-title = Watched folders
locations-managed-hint = Uploads and imports are copied in here. Each location takes the kinds it ticks; the catch-all takes the rest.
locations-watched-hint = Folders of packs indexed where they are. Hoard never changes the files in them, and looks for new and removed folders every 15 minutes.
locations-managed-empty = None yet, so there's nowhere to put an upload. Add one below.
locations-reachable = Reachable
locations-unreachable-now = Can’t be reached right now
# Badge on the location that takes every kind no other location takes.
locations-catch-all-tag = catch-all
locations-packs =
    { $count ->
        [one] { $count } pack
       *[other] { $count } packs
    }
locations-unreachable = can’t be reached
locations-scanning = Scanning…
locations-scan = Scan now
locations-edit = Edit
locations-catch-all-locked = To change this, make another location the catch-all
# Around the name of the locations-rebalance button, shown in italics between the two.
locations-edit-hint-before = Applies to files added from now on. To move what's stored already, use
locations-edit-hint-after = below.
locations-save = Save
locations-rebalance = Move stored files to match
locations-rebalance-hint = After changing what a location takes: files already stored move to the location their kind goes to now.
locations-add-title = Add a location
locations-add-hint = Another disk for some kinds of files, or a folder of packs you already have.
# Adding a location starts with a choice of two cards: a folder, or a bucket in S3 storage (titled locations-s3-title).
locations-kind-question = What kind of location is it?
locations-kind-folder = A folder
locations-kind-folder-hint = On a disk or NAS share mounted into the container, or one that Dropbox, Google Drive, OneDrive or iCloud Drive keeps in sync. Hoard can keep files there, or watch packs you already have.
locations-kind-folder-hint-desktop = On this computer, another disk or a NAS share, or one that Dropbox, Google Drive, OneDrive or iCloud Drive keeps in sync. Hoard can keep files there, or watch packs you already have.
locations-kind-s3-hint = A bucket in Amazon S3 or a service like it: Backblaze B2, Cloudflare R2, Wasabi, MinIO, Garage. Hoard keeps files there.
locations-s3-title = S3 storage
locations-s3-hint = A location at s3://bucket-name is a bucket in this service: AWS, or any S3-compatible one (Backblaze B2, Cloudflare R2, Wasabi, MinIO, Garage on a NAS).
locations-bucket = Bucket
locations-bucket-hint = The name of a bucket that’s there already. The keys above need to be able to list, read and write it.
locations-s3-endpoint = Address
locations-s3-endpoint-placeholder = Empty for AWS; e.g. https://s3.eu-central-003.backblazeb2.com
locations-s3-region = Region
locations-s3-access-key = Access key ID
locations-s3-secret-key = Secret access key
locations-s3-headers = Extra headers
locations-s3-headers-placeholder = Name=value, one a line (for Cloudflare Access, say)
# Placeholder of the secret key and headers fields once they are saved.
locations-s3-kept = Saved (type to replace)
locations-s3-secrets = The keys and headers are kept with the server's settings, and never shown again.
locations-s3-secrets-desktop = The keys and headers are kept in this computer's keychain, and never shown again.
locations-s3-saved = S3 storage saved
locations-s3-save-failed = Couldn't save S3 storage
locations-add-more = Add a location…

## IssuesPanel.vue

# An error toast: $what is one of the -failed messages below, $error is the server's reason.
issues-failed = { $what }: { $error }
issues-load-failed = Couldn't load Issues
issues-started =
    { $count ->
        [one] Started again.
       *[other] Started { $count } things again.
    }
issues-retry-failed = Couldn't retry
issues-dismiss-failed = Couldn't dismiss
issues-dismiss-all-title = Dismiss all { $count }?
# $title is the name of a group of issues.
issues-dismiss-all-body = “{ $title }” is cleared. Anything that goes wrong again is listed again.
issues-dismiss-all = Dismiss all
issues-just-now = just now
issues-minutes-ago = { $mins } min ago
issues-hours-ago = { $hours } h ago
issues-loading = Loading…
issues-none = Nothing has gone wrong.
# A button for every issue in a group: $action is the server's label for what it does to one (like “Retry”).
issues-action-all = { $action } all
issues-open-asset = Open it
issues-open-pack = Show the pack
issues-open-locations = Library locations
# Around the name of the pack or location an issue is in (a link): “in Forest Pack”.
issues-where-before = in
issues-where-after = { "" }
issues-times =
    { $count ->
        [one] { $count } time
       *[other] { $count } times
    }
issues-starting = Starting…
issues-dismiss-named = Dismiss { $title }
issues-dismiss = Dismiss
issues-show-fewer = Show fewer
issues-show-all = Show all { $count }
issues-not-listed = { $count } more aren’t listed.

## archive.ts

archive-anyway = Archive anyway
archive-failed = Couldn't archive: { $error }
# The button on the “archived” toast that brings things back.
archive-undo = Undo
archive-restore-failed = Couldn't restore: { $error }
# How much was archived, restored or deleted, used inside other messages as $what.
archive-count-packs-and-assets =
    { $packs ->
        [one] { $packs } pack
       *[other] { $packs } packs
    } and { $assets ->
        [one] { $assets } asset
       *[other] { $assets } assets
    }
archive-count-packs =
    { $packs ->
        [one] { $packs } pack
       *[other] { $packs } packs
    }
archive-count-assets =
    { $assets ->
        [one] { $assets } asset
       *[other] { $assets } assets
    }
archive-count-nothing = nothing

## ArchiveView.vue

archive-load-failed = Couldn't load the archive: { $error }
# A confirm dialog's text: $uses says which projects use what's going (projects-usage-body), $body is the usual warning.
archive-warning-with-uses = { $uses } { $body }
# $what is one of the archive-count- messages.
archive-restored = Restored { $what }
archive-purged = Deleted { $what } for good
archive-purge-failed = Couldn't delete: { $error }
archive-purge-title = Delete { $name } for good?
# $size is an amount of storage, like “2.4 GB”.
archive-purge-pack-body =
    Its { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    } and { $size } of files go too, except files another pack shares. This can't be undone.
archive-purge = Delete forever
archive-purge-asset-body = Its file is freed unless another asset shares it. This can't be undone.
archive-empty-title = Empty the archive?
archive-empty-body = { $what } will be deleted for good, and their files freed. This can't be undone.
archive-empty = Empty archive
archive-title = Archive
archive-intro = Archived packs and assets are out of search, the counts and the tag list. Restore them, or delete them for good to free their space.
archive-loading = Loading…
archive-is-empty = The archive is empty
archive-is-empty-hint = Archive a pack or an asset and it waits here until you restore it or delete it for good.
archive-packs = Packs
archive-assets = Assets
archive-asset-count =
    { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    }
# $when is how long ago, like “3 days ago”.
archive-archived = archived { $when }
archive-from = from { $pack }
archive-restore = Restore
archive-show-more = Show more ({ $count } left)

## mine.ts

projects-favorite-add-failed = Couldn't add to your favorites: { $error }
projects-favorite-remove-failed = Couldn't take out of your favorites: { $error }
projects-save-search-failed = Couldn't save the search: { $error }
# $name is a saved search's name.
projects-forget-search-failed = Couldn't remove { $name }: { $error }
projects-change-search-failed = Couldn't change { $name }: { $error }

## projects.ts

# A list: $items is every entry but the last, joined with projects-list-separator.
projects-list-and = { $items } and { $last }
projects-list-separator = ,{ " " }
# One project that uses something, with a few of the files it uses: “Forest (props/crate.obj and 2 more)”.
projects-use = { $name } ({ $files })
projects-use-more = { $count } more
projects-other =
    { $count ->
        [one] { $count } other project
       *[other] { $count } other projects
    }
# Title of the warning before archiving or deleting something a project uses.
projects-usage-title-one = { $name } uses this
projects-usage-title = { $count } projects use this
# $list names the projects (see projects-use).
projects-usage-body-one = Used in { $list }: its next hoard sync takes them out.
projects-usage-body = Used in { $list }: each one’s next hoard sync takes them out.

## uploader.ts

upload-network-error = network error
# Why an upload request was given up on and sent again: it sent and heard nothing for $seconds.
upload-no-reply = no reply for { $seconds } s
# A failed upload request being sent again: $what as in upload-gave-up, $attempt the attempt being made of
# $attempts, $error why the last one failed.
upload-retrying = Retrying { $what } ({ $attempt } of { $attempts }): { $error }
# An upload error after every retry failed: $what is the part that failed (a file's path, upload-batch or
# upload-finish), $error the last reason.
upload-gave-up = { $what }: { $error } after { $attempts } attempts
upload-failed-plain = failed
upload-already-imported = already imported
upload-part-failed = upload failed ({ $status })
upload-batch = batch of { $count } files
upload-batch-failed = batch failed ({ $status })
upload-finish = finish upload

## UploadQueue.vue

# Time an upload has left.
upload-eta-seconds = { $s } s left
upload-eta-minutes = { $min } min left
upload-eta-hours = { $h } h left
upload-queue = Imports
upload-importing = Importing { $count } packs
# Amounts of data, like “12 MB of 3.1 GB”.
upload-bytes-of = { $sent } of { $total }
# Upload speed: $size is an amount of data, like “12 MB”.
upload-rate = { $size }/s
upload-waiting = Waiting
upload-unpacking = Uploaded, now unpacking
upload-already = Already in the library
upload-stopped = Stopped
upload-files-of = { $done } of { $total } files
upload-resumed = resumed, { $size } were already there
# $name is the pack that already has these files.
upload-skipped = These exact files were already imported as “{ $name }”, so they were skipped.
# $error is why the upload stopped.
upload-error = { $error }. Your progress is kept: retry, or drop the same files again later.
upload-retry = Retry
# $name is the pack the library has already that these files go into.
upload-update = Update “{ $name }”
upload-copy = Import as a copy
# $name is the pack the library has already that the upload goes into.
upload-into = Going into “{ $name }”, which is in the library already: new files are added and changed ones replaced.
upload-own-pack = Make it a pack of its own
upload-dismiss = Dismiss
upload-cancel = Cancel
upload-minimize = Minimize
upload-expand = Show imports
# The folded-down queue: how many packs are importing and how far along they are, like “Importing 3 · 42%”.
upload-pill = Importing { $count } · { $percent }%
# The folded-down queue when nothing is importing but some imports stopped.
upload-pill-stopped = Stopped: { $count }
# An import cut short by the page reloading or closing.
upload-interrupted = Interrupted
upload-resume = Resume
upload-resume-all = Resume all
upload-resume-hint-folder = Pick the same folder again, or drop it on the page, to carry on where it stopped.
upload-resume-hint-file = Pick the same file again, or drop it on the page, to carry on where it stopped.
upload-not-same = Those aren’t the same files, so nothing was resumed.
upload-permission-denied = The browser wasn’t allowed to read the files again. Pick them instead.

## PacksView.vue

# $error is why it failed.
packs-rename-failed = Couldn't rename: { $error }
packs-collection-deleted = Deleted the collection { $name }
packs-delete-failed = Couldn't delete: { $error }
packs-status-uploading = Uploading (files received so far)
packs-status-ingesting = Unpacking and tagging
packs-status-analyzing = LLM is tagging
packs-status-ready = Ready
packs-status-failed = Failed
packs-retag-failed = Couldn't start retagging: { $error }
packs-read-files-failed = Couldn't read the pack's files: { $error }
packs-context-load-failed = Couldn't load the pack's store details: { $error }
packs-undo-store-failed = Couldn't take off the store page: { $error }
packs-context-save-failed = Couldn't save store details: { $error }
packs-unreal-load-failed = Couldn't load the Unreal conversion status: { $error }
packs-unreal-discard-title = Discard the originals?
packs-unreal-discard-body = The original .uasset files in { $name } go once converted. Unreal-only data in them, such as material graphs, is lost for good.
packs-unreal-discard-confirm = Convert and discard
packs-unreal-convert-failed = Couldn't start the conversion: { $error }
# A fact shown on a pack's row.
packs-unreal-fact-converted = { $done } converted from Unreal
packs-unreal-fact-packages =
    { $left ->
        [one] { $left } Unreal package
       *[other] { $left } Unreal packages
    }
packs-unreal-fact-both = { $done } converted from Unreal, { $left } still packages
packs-thumbs-canceled = Canceled after { $done } of { $total }
packs-thumbs-drew =
    { $count ->
        [one] Drew { $count } model
       *[other] Drew { $count } models
    }
# $lead is packs-thumbs-canceled or packs-thumbs-drew.
packs-thumbs-result =
    { $improved ->
        [one] { $lead }: { $improved } thumbnail replaced.
       *[other] { $lead }: { $improved } thumbnails replaced.
    }
packs-thumbs-result-failed =
    { $improved ->
        [one] { $lead }: { $improved } thumbnail replaced, { $failed } couldn't be drawn.
       *[other] { $lead }: { $improved } thumbnails replaced, { $failed } couldn't be drawn.
    }
packs-archived = Archived { $name } and its { $count } assets
packs-blobs-bad = { $count } files failed their last integrity check.
packs-collections = Collections
packs-browse-named = Browse { $name }
packs-collection-name = Collection name
packs-save = Save
packs-cancel = Cancel
packs-assets =
    { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    }
packs-updated = Updated { $date }
packs-collection-download = Download (.zip)
packs-collection-credits = Credits
packs-collection-credits-title = Who made the packs these assets come from, their licenses and the credit lines they ask for
packs-rename = Rename
packs-delete = Delete
packs-packs = Packs
packs-empty = No packs yet. Drop a zip or a folder anywhere on this page to add one.
packs-find = Find a pack
packs-find-placeholder = Find a pack by name, store, license or tag
# The packs' orders reuse the library's (app-sort-*), plus how many assets each has. The button beside it
# that turns the order round is named for the way it goes now: packs-sort-new/-old for either date,
# packs-sort-size/-smallest, packs-sort-assets/-fewest.
packs-sort = Order
packs-sort-new = Newest first
packs-sort-old = Oldest first
packs-sort-size = Biggest first
packs-sort-assets = Most assets first
packs-sort-count = Asset count
packs-sort-smallest = Smallest first
packs-sort-fewest = Fewest assets first
# Label for a row of asset kind chips that filter the packs.
packs-with-kind = Packs with
packs-kind-any = Any kind
# Above the pack cards, before how many assets they hold and their size.
packs-count =
    { $count ->
        [one] { $count } pack
       *[other] { $count } packs
    }
packs-state = Status
packs-state-any = Any status
packs-state-working = Working on
packs-state-failed = Failed
packs-state-untagged = Not described yet
packs-state-unlicensed = No license noted
packs-store = Store
packs-store-any = Any store
packs-store-from = From { $store }
packs-store-none = No store page
packs-shown-of = { $shown } of { $total }
packs-clear = Clear
packs-no-match = No packs match.
packs-clear-all = Clear the search and filters
packs-pack-name = Pack name
packs-thumbs-drawing = Drawing thumbnails in this browser…
packs-thumbs-drawing-count = Drawing thumbnails in this browser: { $done } of { $total }…
packs-thumbs-stopped = Stopped: { $error }
packs-thumbs-none = Every model here already has a thumbnail drawn with all its textures.
packs-dismiss = Dismiss
packs-license = License: { $license }
packs-license-tier = License: { $license } ({ $tier })
packs-license-not-found = not found
# Shown around the store's name, which may be a link: “From Fab”.
packs-from-before = From
packs-from-after = { "" }
packs-added = Added { $date }
pack-panel-label = About this pack
pack-panel-hide = Hide the pack’s details
# The pack panel’s cover, when it goes through the pack’s own pictures (previews, screenshots, marketing shots):
# buttons to step back and on, and one dot per picture.
pack-cover-previous = Previous picture
pack-cover-next = Next picture
# A dot: it is picture $n of the $count.
pack-cover-picture = Picture { $n } of { $count }
pack-panel-kinds = What’s in it
pack-panel-all = All packs
packs-download = Download pack (.zip)
packs-store-details = Store details
packs-more-named = More actions for { $name }
packs-more = More
# The small button on a pack's card that opens its details beside the cards. $name is the pack's name.
packs-about-named = About { $name }
# A notice above the packs when background work stopped because the server's disk filled up.
packs-paused-disk = Imports are paused: the disk is full
# The same notice when the server ran out of memory.
packs-paused-memory = Imports are paused: the server ran out of memory
# The same notice when Hoard's cache (thumbnails, scratch, downloaded programs) reached the limit set in Settings.
packs-paused-cache = Imports are paused: Hoard's cache reached its limit
packs-paused-cache-what = What was waiting stays queued, and starts again by itself once the cache is back under its limit. If work was stopped partway, raise the limit in Settings → Performance, or make room, then resume.
packs-paused-what = What was waiting stays queued and carries on where it left off. Make room, then resume.
packs-paused-resume = Resume
packs-rename-more = Rename…
packs-retag-rules = Re-run offline tagger
packs-retag-llm = Re-run LLM tagger
packs-make-thumbs = Make thumbnails in this browser
packs-make-thumbs-title = Open each model in a 3D viewer out of sight, one at a time, and use its picture as the thumbnail where that's better than the server's
packs-make-thumbs-title-desktop = Open each model in a 3D viewer out of sight, one at a time, and use its picture as the thumbnail where that's better than the one Hoard made
packs-read-files = Read the pack's files again
packs-credits = Download credits
packs-credits-title = CREDITS.md: who made the pack, its license and the credit line it asks for
packs-unreal-open = Convert Unreal content…
packs-archive = Archive pack
packs-unreal-intro = Hoard reads Unreal packages itself and stores what's inside as ordinary files: textures as PNG or EXR, sounds as WAV, materials as JSON. The converted file takes the package's place, keeping its tags, links and collections.
# Each follows a bold count of Unreal packages, $count (English doesn't change with it).
packs-unreal-converted =
    { $count ->
       *[other] converted
    }
packs-unreal-converted-kept =
    { $count ->
       *[other] converted, { $kept } with the original kept
    }
packs-unreal-pending =
    { $count ->
       *[other] not looked at yet
    }
packs-unreal-needs-editor =
    { $count ->
       *[other] waiting for Unreal Editor
    }
packs-unreal-unsupported =
    { $count ->
       *[other] with no common format
    }
packs-unreal-failed =
    { $count ->
       *[other] failed
    }
packs-unreal-reasons = Why packages are left
# Followed by a command to run, then packs-unreal-editor-after.
packs-unreal-editor-before = Meshes and animations need Unreal Editor. On a machine with Unreal installed, run
packs-unreal-editor-command = hoard unreal-worker --editor <path to UnrealEditor-Cmd>
packs-unreal-editor-after = ; it exports them as FBX and uploads the results here.
packs-unreal-discard = Discard the original .uasset files once converted
packs-unreal-discard-hint = Frees the space. Unreal-only data, such as material graphs, is lost.
packs-unreal-drop = Delete packages with no common format
packs-unreal-drop-hint = Blueprints, levels and other engine-only assets.
packs-unreal-convert = Convert
# Followed by an example file name, then packs-context-hint-after.
packs-context-hint-before = Where the pack came from and what the seller says about it. The LLM tagger reads this with every file, so a store blurb like "120 ice and fire spells" helps it name
packs-context-hint-after = .
packs-store-auto = Found automatically: the pack names this page itself.
packs-store-not-this = Not this one
packs-lookup-label = Search the stores for
packs-lookup-placeholder = The pack's name in the store
packs-lookup-searching = Searching…
packs-lookup-search = Search stores
packs-lookup-hide = Hide
# $clues are words found in the pack's files, joined with “ · ”.
packs-lookup-clues = From the pack’s files: { $clues }.
# $queries is a list of packs-lookup-quoted.
packs-lookup-also = Also searched { $queries }.
packs-lookup-quoted = “{ $query }”
packs-lookup-nothing = Nothing on Fab, itch.io, Kenney or OpenGameArt looks like it. Try fewer or different words.
packs-lookup-use = Use
# Clicking Use on a store match lays it out field by field: what Store details has now beside what the store says,
# each with a checkbox to take it or leave it.
packs-review-now = Now
packs-review-store = From the store
packs-review-same = Same
packs-review-read-page = Read from the page when you save
packs-review-take =
    { $count ->
        [one] Fill in 1 field
       *[other] Fill in { $count } fields
    }
# Followed by a “Search again” button, then packs-lookup-again-after.
packs-lookup-searched = Searched { $date }.
packs-lookup-again = Search again
packs-lookup-again-after = .
packs-lookup-unreachable = Couldn't reach { $stores } this time.
# Followed by links to store searches, then packs-lookup-browser-only.
packs-lookup-also-look = Also look on
packs-lookup-links-and = { " " }and{ " " }
packs-lookup-browser-only = (they can only be searched in your browser); paste the page's address below.
packs-lookup-open = Find in stores…
packs-store-placeholder = Fab, itch.io, Humble Bundle…
packs-seller = Seller
packs-seller-placeholder = Who made it
packs-license-label = License
packs-license-placeholder = Fab Standard License, CC BY 4.0…
packs-license-tier-label = License tier
packs-license-tier-placeholder = Personal, Professional…
# A checkbox under the license: on Save, the pack's assets with a license of their own go by the pack's instead.
packs-own-licenses =
    { $count ->
        [one] 1 asset has a license of its own: make it go by the pack's too
       *[other] { $count } assets have a license of their own: make them go by the pack's too
    }
packs-store-page = Store page
packs-store-text = Description from the store
packs-store-text-placeholder = Paste the listing text, or leave empty to fetch it from the store page.
packs-store-text-fetch = Saving fetches the description from the store page.
packs-readme = README found in the pack
packs-save-retag = Save and re-run LLM tagger

## AssetDetail.vue

# The parts of the detail panel that load when first shown; each completes "Loading …" and "Couldn't load …".
asset-lazy-3d-viewer = the 3D viewer
asset-lazy-text = the text
asset-lazy-text-viewer = the text viewer
asset-lazy-image-viewer = the image viewer
asset-lazy-material-preview = the material preview
asset-lazy-material-viewer = the material viewer
asset-lazy-sprite-player = the sprite player
asset-lazy-sheet-view = the sprite sheet viewer
# How a linked file relates to this asset, shown small beside its name in the Needs / Used by lists.
asset-rel-texture = texture
asset-rel-buffer = geometry data
asset-rel-material = material file
asset-rel-animation = animation
asset-rel-library = linked file
asset-rel-guess = probably goes with
asset-rel-sidecar = store details
asset-rel-variant = variant
# A sprite sheet and a loose image that is one of its sprites, saved on its own as well.
asset-rel-sprite = sprite
asset-rel-sample = sample
# A model and the file beside it holding the import options its author set (Kiwicat's crate.glb.import).
asset-rel-options = import options
# Beside a material this texture belongs to: what kind of map it is in it. $role is the map's role, lowercase ("normal").
asset-role-map = { $role } map
# Beside a material a model wears: how many maps it has.
asset-maps-count =
    { $count ->
        [one] { $count } map
       *[other] { $count } maps
    }
# Headings of the lists of linked files.
asset-needs = Needs
asset-animations = Animations
asset-sprites = Sprites
asset-used-by = Used by
# On a sprite sheet, its sprites the pack has as separate images too; on one of those, the sheet it is in.
asset-loose-sprites = Also as separate files
asset-in-sheet = In sprite sheet
# On an asset the pack has in several formats, its other formats; on one of those, the format it is shown as.
asset-other-formats = Other formats
asset-shown-as = Shown in the library as
# "Download as": converting the file on the server.
asset-conversion-failed = conversion failed
asset-as-converting = Converting…
asset-as-converting-percent = Converting… { $percent }%
asset-as-queued = Queued…
asset-download = Download
# Heading of the foldable section at the end of an asset’s details that holds its download buttons.
asset-download-heading = Download
asset-as-label = Download as
# The arrow beside the detail's Download button, showing or hiding "Download as" (other formats and sizes).
asset-as-toggle = More ways to download
# The first "Download as" choice; $format is the file's own format, like PNG.
asset-as-original = { $format } (original format)
# In "Download as", the group of the asset's other formats the pack has as files of their own.
asset-as-pack-files = The pack’s own files
asset-as-size = Size
asset-as-full-size = Full size
# $size is a number of pixels, like 2048.
asset-as-up-to = Up to { $size } px
asset-as-hint = Pick a size or another format
# The File section's rows: labels, and values that are words.
asset-meta-size = Size
asset-meta-length = Length
asset-meta-sample-rate = Sample rate
asset-meta-channels = Channels
asset-meta-mono = Mono
asset-meta-stereo = Stereo
asset-meta-bit-depth = Bit depth
asset-meta-bits = { $bits }-bit
asset-meta-color-space = Color space
# How a texture's engine reads its values: "sRGB" (not translated), or this: used as they are, as for roughness.
asset-meta-linear = Linear
asset-meta-level = Level
# A sound's loudness; $peak and $rms are decibels with one decimal, like -3.2.
asset-meta-level-value = peak { $peak } dBFS, RMS { $rms } dBFS
asset-meta-level-clips = peak { $peak } dBFS, RMS { $rms } dBFS, clips
asset-meta-loop = Loop
# A sound's loop; $start and $end are times like 0:01.5.
asset-meta-loop-value = { $start } to { $end }
asset-meta-playback = Playback
asset-meta-one-shot = One-shot
# How a sound starts and ends, as measured.
asset-meta-envelope = Envelope
# $attack is how long a sound takes to reach its loudest, $tail how long it goes on after, both like "5 ms" or
# "1.2 s". Shown after a shape (hit, swell, sustained) when it has one.
asset-meta-envelope-times = attack { $attack }, tail { $tail }
# A sound that starts sharply and dies away.
asset-meta-envelope-hit = hit
# A sound that builds up to its loudest.
asset-meta-envelope-swell = swell
# A sound that starts quickly and holds its level.
asset-meta-envelope-sustained = sustained
asset-meta-tone = Tone
# How bright a sound is ($khz, its spectral centroid in kilohertz, like 1.5) and how noisy ($noise: 0 for a pure tone,
# 100 for white noise).
asset-meta-tone-value = brightness { $khz } kHz, noise { $noise }%
asset-meta-pitch = Pitch
# How far a sound's pitch rises (or, below, falls) from start to end; $octaves is a number like 1.5.
asset-meta-pitch-rises =
    { $octaves ->
        [one] rises { $octaves } octave
       *[other] rises { $octaves } octaves
    }
asset-meta-pitch-falls =
    { $octaves ->
        [one] falls { $octaves } octave
       *[other] falls { $octaves } octaves
    }
# Under Playback: the file's end runs into its start without a click, so it can be played in a loop.
asset-meta-loops-cleanly = Loops cleanly
asset-meta-tempo = Tempo
asset-meta-tempo-heard = about { $bpm } BPM, as heard
asset-meta-tempo-heard-or = about { $bpm } BPM (or { $alt }), as heard
asset-meta-key = Key
# A key and its place on the Camelot wheel, as DJs write keys: "A minor (8A)".
asset-meta-key-value = { $key } ({ $camelot })
asset-meta-key-heard = { $key }, as heard
# A musical key: "E♭ major", "F♯ minor". The note is a letter name with ♭ or ♯.
music-key-major = { $note } major
music-key-minor = { $note } minor
asset-meta-root-note = Root note
asset-meta-cue-markers = Cue markers
asset-meta-library = Library
asset-meta-keywords = Keywords
asset-meta-title = Title
asset-meta-artist = Artist
asset-meta-album = Album
asset-meta-genre = Genre
# The program a sound was made with, as the file says ("Logic Pro X").
asset-meta-made-with = Made with
asset-meta-generator = Generator
# The hint on a value that's also a tag (an artist, a genre); clicking it shows everything with the tag.
asset-meta-everything-with = Show everything tagged { $tag }
asset-meta-saved-with = Saved with
asset-meta-color-mode = Color mode
asset-meta-layers = Layers
asset-meta-range = Range
asset-meta-hdr = HDR (preview is tone-mapped)
asset-meta-format = Format
asset-meta-large-document = Large document (PSB)
asset-meta-ai = AI
asset-meta-ai-made = Made with generative AI
asset-meta-ai-edited = Edited with generative AI
# What said the picture was made with AI, when the file doesn't say more precisely.
asset-meta-ai-how-metadata = metadata
# A Stable Diffusion front end's settings, kept in a PNG.
asset-meta-ai-how-generator = generator settings
# The IPTC photo metadata field that says how a picture was made.
asset-meta-ai-how-iptc = IPTC digital source type
# $made is "Made with generative AI" or "Edited with generative AI"; $how is what says so (from the server, in English, like "generator settings").
asset-meta-ai-says = { $made }, says its { $how }
# As above, with $by the tool or company that made it.
asset-meta-ai-by-says = { $made } ({ $by }), says its { $how }
asset-meta-provenance = Provenance
asset-meta-c2pa = Has C2PA Content Credentials
asset-meta-compression = Compression
asset-meta-note = Note
asset-meta-maps = Maps
asset-meta-sizes =
    { $count ->
        [one] Size
       *[other] Sizes
    }
asset-meta-triangles = Triangles
asset-meta-vertices = Vertices
asset-meta-meshes = Meshes
asset-meta-materials = Materials
asset-meta-animations = Animations
asset-meta-skins = Skins
# The options a model's author set for it in a file beside it (Kiwicat's crate.glb.import), listed by Kiwicat's own names.
asset-meta-import-options = Import options
asset-meta-unreal-asset = Unreal asset
# $class is the Unreal asset class (StaticMesh); $engine the engine version (5.3).
asset-meta-unreal-saved-with = { $class }, saved with UE { $engine }
asset-meta-package = Package
asset-meta-cooked = Cooked (game build): previews and sources are stripped
asset-meta-tiling = Tiling
asset-meta-seamless = Seamless on both axes
asset-meta-analysis-error = Couldn't fully read this file: { $error }
asset-copy-blocked = Couldn’t copy: the browser blocked it
asset-save-error = Couldn't save: { $error }
asset-tag-removed = Removed { $tag }
asset-tag-restored = Put { $tag } back
asset-tags-added =
    Added { $count ->
        [one] { $count } tag
       *[other] { $count } tags
    }
asset-tags-accepted =
    Kept { $count ->
        [one] { $count } guessed tag
       *[other] { $count } guessed tags
    }
asset-reviewed = Reviewed
asset-reviewed-on-title = Reviewed: rules and the AI leave its tags alone. Click to take the mark off (R)
asset-reviewed-off-title = Mark as reviewed, so rules and the AI leave its tags alone (R)
asset-reviewed-on = Marked reviewed
asset-reviewed-off = Took the reviewed mark off
# $name is an asset's name.
asset-reviewed-on-named = Marked { $name } reviewed
asset-reviewed-off-named = Took the reviewed mark off { $name }
asset-undo = Undo
asset-play-error = Couldn't play this file: { $error }
# The note after a copy button is used: "Copied" and what was copied.
asset-copied-hash = Copied hash
asset-copied-toml = Copied toml
asset-copied-id = Copied id
asset-copied-link = Copied link
# "This file was <file name>" then one of these: its Unreal class ($class) and the engine version that saved it ($engine).
asset-origin-before = This file was
asset-origin-class-engine = , a { $class } saved by UE { $engine }.
asset-origin-class = , a { $class }.
asset-origin-engine = { " " }saved by UE { $engine }.
asset-origin-end = { "." }
# Who converted an Unreal file and when; $date is the date, $notes the converter's notes.
asset-origin-editor = Unreal Editor exported it on { $date }.
asset-origin-editor-notes = Unreal Editor exported it on { $date } ({ $notes }).
asset-origin-hoard = Hoard read it out of the package on { $date }.
asset-origin-hoard-notes = Hoard read it out of the package on { $date } ({ $notes }).
asset-origin-download = Download the original .{ $ext }
asset-origin-discarded = The original package was discarded after conversion.
# An asset's history, a section near the bottom of its details: each change made to it, the latest first.
history-heading = History
history-loading = Loading…
history-none = Nothing has been changed here yet.
history-load-failed = Couldn't load the history: { $error }
# Who made a group of changes. $who is a person's name.
history-by-ai = AI
history-by-rule = A rule
history-by-someone = Someone
history-by-app = { $who } through an app
history-by-assistant = { $who } through an assistant
history-field-description = Description
# One change to a tag. "Kept" is a person accepting a tag the AI or a rule suggested.
history-tag-added = Tagged { $tag }
history-tag-removed = Took off { $tag }
history-tag-kept = Kept the suggested tag { $tag }
history-tag-changed = Changed the tag { $tag }
# $unit is a unit's name, $role (and $from, $to) an asset's role in it, such as "Skin (red)".
history-unit-joined = Added to { $unit } as { $role }
history-unit-left = Taken out of { $unit } (was { $role })
history-unit-role = In { $unit }: { $from } → { $to }
history-unit-gone = a deleted unit
history-reviewed = Marked reviewed
history-unreviewed = Marked not reviewed
# One change to a field. $field is its name (Name, Category, Rating…), $from and $to what it was and became.
history-set = { $field }: set to { $to }
history-cleared = { $field }: cleared (was { $from })
history-changed = { $field }: { $from } → { $to }
# Beside each change, for those who can edit: puts back what it was before that change.
history-revert = Revert
history-revert-title = Put back what this change changed
history-reverted = Reverted: { $change }
history-revert-failed = Couldn't revert that: { $error }
asset-details = Asset details
# Between an asset's category and its pack's name at the top of the panel: "texture in Forest Pack".
asset-in-pack = in
asset-previous = Previous asset
asset-next = Next asset
asset-favorite = Favorite
asset-favorite-on-title = In your favorites (F takes it out)
asset-favorite-off-title = Add to your favorites (F)
# The button that shares a link to the asset (on a phone, the share sheet; elsewhere it copies the link).
asset-share = Share
asset-share-title = Share a link to this asset (whoever opens it signs in to Hoard first)
asset-layout-panel = Show in a side panel
asset-layout-page = Show full page
asset-layout-page-title = Show full page: a big preview beside the details
asset-close = Close details
asset-rename-title = Click to rename
asset-name = Name
asset-views-alt = The model from four directions
asset-inspect-aria = Inspect { $name } full screen
asset-inspect-title = Inspect: zoom, tile, channels
asset-playback-position = Playback position
# The sound's position for screen readers; $current and $duration are times like 0:12.
asset-playback-value = { $current } of { $duration }
asset-pause = Pause
asset-play = Play
asset-waveform-drawing = Drawing waveform…
asset-waveform-skipped = No waveform for files this big
asset-play-animation = Play as animation
asset-show-views = Show the four-view sheet the tagger saw
# A model's measured views: a 3/4 view and flat front, right, back, left and top views over a metric grid, and what it's
# made of, weighs and which side is its front.
measured-heading = Measured views
measured-material = Material
measured-weight = Weight
measured-front = Front
measured-unknown = Not known
measured-guessed-word = Guessed from the word “{ $word }” in its name, tags or materials
measured-estimated-solid = Estimated: { $volume } m³ solid × { $density } kg/m³ ({ $material })
measured-estimated-walls = Estimated: { $area } m² of { $wall } mm walls × { $density } kg/m³ ({ $material }), rough
measured-weight-invalid = Type a weight in kilograms, like 2.5
measured-make-front-view = Make the { $view } view the front
measured-view-right = right
measured-view-back = back
measured-view-left = left
measured-material-wood = Wood
measured-material-metal = Metal
measured-material-plastic = Plastic
measured-material-glass = Glass
measured-material-ceramic = Ceramic
measured-material-stone = Stone
measured-material-concrete = Concrete
measured-material-fabric = Fabric
measured-material-paper = Paper
measured-material-organic = Organic matter
measured-material-rubber = Rubber
measured-material-leather = Leather
measured-weight-after-views = Worked out once the measured views are drawn
# $side is the side of the file that is the front: +x, -z or -x
measured-front-set = The file's { $side } side, set by hand
measured-front-file = As the file has it (+z)
measured-front-saved = Front saved. The views turn to match.
measured-alt = The model from six directions over a metric grid: 3/4, front, right, back, left and top
measured-failed = The measured views couldn't be drawn for this model.
measured-is-front = The front
measured-make-front = Make this the front
measured-piece = Piece
measured-whole-file = The whole file
asset-palette = Colors in the picture
# A color swatch; $hex is the color (#3a5f2c), $percent how much of the picture it covers.
asset-swatch-title = { $hex }, { $percent }% of the picture. Find assets with this color
asset-swatch-aria = Find assets with { $hex }, { $percent }% of this picture
asset-more-like-this = More like this
asset-desc-label = Your description
asset-desc-placeholder = What it is, where you'd use it…
asset-save = Save
asset-cancel = Cancel
asset-desc-family = Saves to all { $count } variants
asset-desc-edit = Edit description
asset-desc-write = Write a description
asset-desc-ai = Written by AI
asset-desc-file = From the file
# "From the <link>Fab page</link> (the whole pack)": the label over a pack's store description. The middle part is a link.
asset-desc-store-before = From the
# $store is the store's name, like Fab or itch.io.
asset-desc-store-page = { $store } page
asset-desc-store-page-unnamed = store page
asset-desc-store-after = (the whole pack)
asset-less = Less
asset-more = More
asset-tags = Tags
asset-tag-add-label = Add a tag
asset-tag-add-placeholder = Add a tag, e.g. mood:tense
asset-apply-family = Apply changes to all { $count } variants
asset-tags-accept-all =
    Keep all { $count ->
        [one] { $count } guess
       *[other] { $count } guesses
    }
asset-tags-accept-all-title = Keep every tag the rules and the AI guessed as your own
# Before a list of tags someone removed, which the taggers won't put back; each can be clicked to restore it.
asset-tags-rejected = Turned down:
asset-tag-restore-title = Put { $tag } back
# Before the broader tags an asset's tags go under, which it doesn't carry itself (a sedan is also under car and vehicle); each can be clicked to show everything under it.
asset-tags-also-under = Also under:
# Under the tag box: tags that assets which look like this one have and it doesn't, each added with a click.
asset-tags-from-similar = Similar ones have:
asset-tag-suggest-title = Add { $tag }
asset-details-heading = Details
asset-field-category = Category
asset-field-license = License
asset-field-source = Source
asset-field-rating = Rating
# Shown in place of an empty value, to fill it in.
asset-field-add = Add
asset-field-new = Add a field
asset-field-name = Field name
asset-field-value = Value
# After a license the asset gets from its pack rather than its own.
asset-field-from-pack = from the pack
asset-field-license-placeholder = Like CC0 or CC-BY 4.0
asset-field-remove-placeholder = Empty to remove it
# $field is a field's name, like "License".
asset-field-edit-title = Edit { $field }
asset-field-saved = Saved { $field }
asset-field-cleared = Cleared { $field }
asset-rate =
    { $count ->
        [one] { $count } star
       *[other] { $count } stars
    }
asset-rated =
    Rated { $count ->
        [one] { $count } star
       *[other] { $count } stars
    }
asset-rating-clear-title = Click again to clear the rating
asset-rating-cleared = Cleared the rating
# An asset's rating: the star it has now, clicked again, takes it down to one fewer.
asset-rating-down-title =
    Click again for { $count ->
        [one] { $count } star
       *[other] { $count } stars
    }
asset-collections = Collections
asset-collection-remove = Remove from { $name }
asset-collection-add-another = Add to another
asset-collection-add = Add to collection
asset-units = Units
asset-unit-add = Add to unit
asset-unit-add-another = Add to another
asset-unit-make = Make a unit from this
# $name is a unit's name.
asset-unit-remove = Take it out of { $name }
# A song that comes in several files (an intro, a loop, an instrumental version), in its details and its parts'.
song-parts = Parts
# Followed by the song's name, which opens it.
song-part-of = Part of
song-edit = Edit parts
song-ungroup = Ungroup
song-ungrouped = { $name } is separate sounds again
song-take-out = Take { $name } out of the song
song-taken-out = { $name } is on its own again
song-made = { $name } is one song now
song-change-failed = The song couldn't be changed: { $error }
song-maybe = May belong to this song
# Heading over one or more sounds that may make a song with the one shown.
song-maybe-with = May be one song with
song-maybe-note = The names match, but the recordings don't clearly sound the same.
song-add = Add
song-turn-down = Leave out
song-field-section = Section
song-field-number = Number
song-field-version = Version
song-field-layer = Layer
song-version-placeholder = e.g. instrumental
song-layer-placeholder = e.g. drums
# Which section of a song a file is. A stinger is a short musical phrase played over something that happens.
song-original = Original
song-keep-looping = Keep looping
song-next = Next: { $part }
song-next-title = Moves on when this pass of the loop ends
song-section-whole = Whole song
song-section-intro = Intro
song-section-loop = Loop
song-section-part = Part
song-section-transition = Transition
song-section-ending = Ending
song-section-outro = Outro
song-section-stinger = Stinger
asset-used-in = Used in
# $name is a project's name.
asset-used-in-title = Show what { $name } has
# $when is "today", "yesterday", "12 days ago" or a date.
asset-used-in-synced = synced { $when }
asset-maps = Maps
# Under a list cut short: how many more it has.
asset-show-more = Show { $count } more
asset-materials-heading =
    { $count ->
        [one] Material
       *[other] Materials
    }
# A list of a material's maps, for screen readers; $name is the material's name.
asset-material-maps-aria = { $name }: maps
asset-variants = Variants ({ $count } takes)
# Headings in an asset's details: across the library, the animations that play on this character's skeleton (the
# same bone names), or the characters this animation plays on. $count is how many there are.
asset-fit-animations = Animations that fit ({ $count })
asset-fit-characters = Characters it fits ({ $count })
asset-copies = Identical copies
asset-copies-note = The same bytes are stored once; these packs ship this file too.
asset-near-copies = Near copies
asset-near-copies-note = The same thing at another size, rate or format. The best copy is marked.
asset-near-copies-best = The same thing at another size, rate or format. This one is the best copy.
asset-near-best = best
asset-unreal-converted = Converted from Unreal
# A model that is one piece of a file of many (a kit), cut out of it: the file's name goes between before and after, a link to it.
asset-piece-heading = One piece of a file
asset-piece-before = Hoard cut it out of
asset-piece-after = on { $date }. The file stays as it is, with its other pieces.
asset-rule-converted = Converted by a rule
# Followed by the original file's name: "A conversion rule made this GLB on 3 May 2026 from tree.obj".
asset-rule-was = A conversion rule made this { $format } on { $date } from
asset-rule-kept-until = The original is kept until { $date }.
# Under a FLAC a conversion rule made from a WAV. The WAV isn’t stored separately: it’s made again from the FLAC, byte for byte.
asset-rule-rebuilt = The FLAC keeps everything that was in the WAV, so the WAV can be downloaded or put back exactly as it was at any time.
asset-rule-put-back = Put the original back
asset-rule-put-back-title = Put back { $file }?
asset-rule-put-back-body = The converted file is deleted and the original takes its place, with its tags, collections and links. The conversion rules leave it alone from then on.
asset-rule-put-back-done = { $file } is back
asset-rule-let-go = The original was deleted once the time Settings keeps originals was up.
asset-unreal-package = From the Unreal package
# "Waiting for Unreal Editor: <reason>. On a machine with Unreal installed, run <command> and it comes back as FBX."
asset-ue-needs-editor-before = Waiting for Unreal Editor: { $reason }. On a machine with Unreal installed, run
asset-ue-needs-editor-after = and it comes back as FBX.
# The placeholder in the command "hoard unreal-worker --editor <path to UnrealEditor-Cmd>".
asset-ue-editor-path = path to UnrealEditor-Cmd
asset-ue-unsupported = Kept as a package: { $reason }.
asset-ue-failed = Conversion failed: { $reason }
# $ext is a file extension, like wav.
asset-recovered = The original .{ $ext } was stored inside this package, and Hoard pulled it out.
asset-recovered-download = Download .{ $ext }
# "Meshes and animations… then run <hoard unreal-worker> next to an Unreal Editor install to get FBX."
asset-ue-meshes-before = Meshes and animations are stored in Unreal's own format. Convert the pack (pack page, More), then run
asset-ue-meshes-after = next to an Unreal Editor install to get FBX.
asset-ue-registry-tags =
    { $count ->
        [one] { $count } asset registry tag
       *[other] { $count } asset registry tags
    }
asset-file = File
asset-bytes = Bytes
asset-source = Source
asset-path = Path
# Under the name of one clip of a file that holds many; then a button that searches for all of them.
asset-take-of = One of { $count } clips from { $file }
asset-take-show-all = Show all
# The tooltip of a folder in the asset's path, which opens that folder of its pack.
asset-path-open-folder = See what else is in { $folder }
asset-download-parts = Download all { $count } parts
asset-download-maps =
    { $count ->
        [one] Download all { $count } map
       *[other] Download all { $count } maps
    }
asset-download-linked =
    { $count ->
        [one] Download with { $count } linked file
       *[other] Download with { $count } linked files
    }
asset-download-only-title = Just this file, without the files it uses
asset-download-only = This file only
asset-include-animations = Include animations in the .zip
asset-include-character = Include the character { $name }
# The ⋯ button at the foot of an asset's details: copying its hoard.toml entry or ID, teaching Hoard the file, archiving it.
asset-actions = More actions
asset-copy-toml = Copy hoard.toml entry
asset-copy-id = Copy ID
asset-teach = Teach Hoard this file
asset-teach-title = Describe this store's file so Hoard reads it (Settings → Store files)
asset-archive = Archive
asset-archive-title = Out of search until it's restored or deleted for good, from the Archive

## ImageViewer.vue

image-channel-red = Red channel
image-channel-green = Green channel
image-channel-blue = Blue channel
image-channel-alpha = Alpha channel
# A channel button's tooltip; $channel is "Red channel" and the like, $key the letter that picks it (R).
image-channel-title = { $channel } ({ $key })
# The background swatches: tooltip, then name for screen readers.
image-bg-checker-title = Checker background (K cycles)
image-bg-black-title = Black background (K cycles)
image-bg-gray-title = Gray background (K cycles)
image-bg-white-title = White background (K cycles)
image-bg-checker = checker background
image-bg-black = black background
image-bg-gray = gray background
image-bg-white = white background
image-inspect-aria = Inspect { $name }
# After the picture's size in the title bar, when a smaller preview is shown; $width and $height are pixels, $bytes the preview's size.
image-preview-size = preview { $width }×{ $height }, { $bytes }
image-preview = preview
image-resolution = Resolution
image-full-title = Load the full { $width }×{ $height } picture (F); zooming in past the preview does too
image-full-loading = Loading full resolution…
image-full-failed = Full resolution didn't load: retry
image-full = Full resolution
image-zoom = Zoom
image-zoom-out-title = Zoom out (−)
image-zoom-out = Zoom out
image-zoom-in-title = Zoom in (+)
image-zoom-in = Zoom in
image-fit-title = Fit (0)
image-fit = Fit
image-actual-title = Actual pixels (1)
image-view = View
image-tile-title = Tile 3×3 to check the seams (T)
image-tile = Tile
image-channels = Channels
image-close = Close (Esc)
image-failed = This image couldn't be loaded.
image-loading = Loading…
# The keyboard help at the bottom; the key-* ones follow a key name.
image-key-gestures = Scroll or pinch to zoom · drag to pan · double-click to zoom in or fit
image-key-tile = tile
image-key-background = background
image-key-full = full resolution
image-key-channels = channels

## SpritePlayer.vue

# $name is the file's name, $frame the frame shown and $count how many frames there are.
sprite-frame-aria = { $name }, frame { $frame } of { $count }
sprite-failed = This one can't be played.
sprite-loading = Loading frames…
sprite-previous = Previous frame
sprite-next = Next frame
sprite-pause = Pause animation
sprite-play = Play animation
sprite-animation = Animation
sprite-all-frames = All frames
sprite-grid-title = How the sheet is cut into frames
sprite-columns = Columns
sprite-rows = Rows
sprite-fps-aria = Frames a second
# Frames per second, after the number box.
sprite-fps = fps

## The sprite sheet viewer (SheetView.vue) and its download formats (AssetDetail.vue)

# Counts under the sheet's preview, joined with " · ".
sheet-sprites =
    { $count ->
        [one] { $count } sprite
       *[other] { $count } sprites
    }
sheet-pages =
    { $count ->
        [one] { $count } page
       *[other] { $count } pages
    }
sheet-animations =
    { $count ->
        [one] { $count } animation
       *[other] { $count } animations
    }
# The box that narrows the list of sprites by name.
sheet-find = Find a sprite
# Under the list of sprites when more match than it draws.
sheet-showing = Showing { $shown } of { $total }
sheet-no-match = No sprite has that in its name.
sheet-failed = This sheet can't be read.
sheet-loading = Loading the sheet…
# Under "Download as" when a sprite sheet format is picked: what the format can say, and so how the sheet comes out
# in it. Sprites are turned to fit more on a page only in formats that can say so.
sheet-note-hoard = Hoard's own: the pages as they are, sprites turned any way and trimmed, with animations and each frame's time.
sheet-note-texturepacker = Sprites turned clockwise and trimmed, with animations by name, as PixiJS and Phaser read them.
sheet-note-clockwise = Sprites turned clockwise and trimmed. It can't hold animations: frames go by their numbered names.
sheet-note-libgdx = Sprites turned counter-clockwise and trimmed. It can't hold animations: frames go by their numbered names.
sheet-note-godot-frames = Sprites never turned, their trim kept as margins, with animations and each frame's time.
sheet-note-godot-tileset = Tiles never turned or trimmed, on a grid of the tile size, keeping the images when they're on one already.
sheet-note-grid = Every sprite upright on its whole canvas, in cells all one size, for anything that cuts a sheet into a grid.
sheet-note-frames = Every sprite upright on its whole canvas, each a PNG named after it.

## TextViewer.vue, TextPreview.vue and text.ts

# What a text file is, in the viewer's title (JSON, XML and the like are left as they are).
text-lang-config = Config
text-lang-table = Table
text-lang-code = Code
text-lang-script = Script
text-lang-text = Text
text-copy-blocked = Couldn’t copy: the browser blocked it
text-read-aria = Read { $name }
text-lines =
    { $count ->
        [one] { $count } line
       *[other] { $count } lines
    }
text-show-as = Show as
text-tree-title = Foldable tree (T)
text-tree = Tree
text-pretty-title = Re-indented (P)
text-pretty = Pretty
text-raw-title = As written (R)
text-raw = Raw
text-document-title = As a document (D)
text-document = Document
text-source-title = The markdown as written (R)
text-source = Source
text-page-title = As a browser shows it from its folder, kept apart from Hoard (P)
text-page = Page
text-page-source-title = The page as written (R)
text-page-aria = { $name } as a page
text-page-error = Couldn’t open this page: { $error }
text-fold = Fold
text-expand-all-title = Unfold everything
text-expand-all = Expand all
text-collapse-all-title = Fold everything
text-collapse-all = Collapse all
text-group-text = Text
text-wrap-title = Wrap long lines (W)
text-wrap = Wrap
text-copy-title = Copy the text (C)
text-copied = Copied
text-copy = Copy
text-download-title = Download the file
text-download = Download
text-close = Close (Esc)
# A big file's first part is shown; $shown and $total are sizes like "1 MB".
text-truncated = Showing the first { $shown } of { $total }.
text-truncated-json = Showing the first { $shown } of { $total } (the tree needs the whole file).
text-show-all = Show all
text-json-error = This JSON doesn't parse: { $error }
text-contents-aria = { $name } contents
text-loading = Loading…
text-load-error = Couldn't load this file: { $error }
text-binary = This file is binary, not text, so there's nothing to read here. Download it to open it in its own tool.
# The keyboard help at the bottom; each follows a key name.
text-key-tree = tree
text-key-pretty = pretty
text-key-raw = raw
text-key-document = document
text-key-source = source
text-key-page = page
text-key-wrap = wrap
text-key-copy = copy
text-key-find = find
text-key-close = close
# The side panel's text preview: its label for screen readers, and the badge over it.
text-preview-aria = Read { $name } full screen
text-preview-read = Read

## JsonTree.vue and JsonPicker.vue

json-items =
    { $count ->
        [one] { $count } item
       *[other] { $count } items
    }
json-keys =
    { $count ->
        [one] { $count } key
       *[other] { $count } keys
    }
json-fold = Fold
json-unfold = Unfold
# $summary is "3 items" or "5 keys".
json-unfold-summary = Unfold { $summary }
json-show-more = Show { $count } more
# After "Show 200 more": how many are left in all.
json-left = of { $count } left
# Under a JSON level cut short in the format wizard.
json-picker-more = … { $count } more

## 3D model viewers (ModelInspector.vue, ModelViewer.vue, modelStage.ts)

# Shown after "Couldn't show this model:" when the 3D viewer's code didn't download; $error is the browser's reason.
model-viewer-failed = the 3D viewer didn't load ({ $error }); reloading the page may help
model-loading-viewer = Loading the 3D viewer…
model-loading = Loading model…
# $error is a reason in lower case, like "the server is still converting this model".
model-show-failed = Couldn't show this model: { $error }
model-preview-failed = Couldn't preview this model: { $error }
model-error-converting = the server is still converting this model
model-error-converting-desktop = Hoard is still converting this model
# $ext is a file extension, like "max".
model-error-no-loader = No browser loader for .{ $ext }
# The full-screen viewer's dialog name.
model-dialog = View { $name } in 3D
# Under the model's name in the full-screen viewer.
model-title-stats =
    { $triangles } tris · { $meshes ->
        [one] { $meshes } mesh
       *[other] { $meshes } meshes
    } · { $materials ->
        [one] { $materials } material
       *[other] { $materials } materials
    }
model-triangles =
    { $count ->
        [one] { $count } triangle
       *[other] { $count } triangles
    }
# Toolbar groups (for screen readers).
model-group-camera = Camera
model-group-shading = Shading
model-group-background = Background
model-group-animation = Animation
model-group-view = View
model-group-show = Show
model-frame-title = Frame the model (F)
model-frame = Frame
model-reset-title = Back to the starting view (R)
model-reset = Reset
model-turn-title = Turn slowly (A)
model-turn = Turn
model-textures-title = Textures (T)
model-textures = Textures
model-full-res-title = Full-resolution textures (H): each texture file as it is, however big; off, light previews of at most 2048 px
# Short for full-resolution textures.
model-full-res = Full-res
model-light-title = Environment light (E)
model-light = Light
model-grid-title = Floor grid (G)
model-grid = Grid
# The background swatches, as read out and in their tooltips.
model-bg-checker = Checker background
model-bg-dark = Dark background
model-bg-gray = Gray background
model-bg-light = Light background
model-bg-env = Environment background
# A background swatch's tooltip; $background is one of the backgrounds above. K is the key that goes to the next one.
model-bg-title = { $background } (K cycles)
model-pause-title = Pause (Space)
model-play-title = Play (Space)
model-pause = Pause
model-play = Play
model-animation-clip = Animation clip
model-animation = Animation
model-plays-on = Plays on
model-plays-everywhere = Use everywhere
model-plays-everywhere-title = Play every animation with this skeleton on { $name }, in their thumbnails too
model-plays-everywhere-done = Animations with this skeleton now play on { $name }. Their thumbnails are being drawn again.
model-plays-everywhere-failed = Couldn't change the character they play on: { $error }
model-rest-pose = Rest pose
model-close-title = Close (Esc)
model-full-screen = Full screen
model-open-full-screen = Open the full-screen 3D viewer
# The view menu on the left of the full-screen viewer.
model-menu-fold = Fold the menu away
model-menu-show = Show the menu
# Read out before the current view's name, which follows it.
model-view-prefix = View:{ " " }
model-menu-render = Render
model-menu-maps = Maps
model-menu-inspect = Inspect
model-mode-final = Final render
model-mode-raw = Raw render
model-mode-color = Base color
model-mode-roughness = Roughness
model-mode-metalness = Metalness
model-mode-normal = Normal
model-mode-ao = Occlusion
model-mode-matcap = Matcap
model-mode-uv = UV checker
model-mode-geometry = Geometries
# A view's tooltip: $mode is its name, $key the key that picks it.
model-mode-title = { $mode } ({ $key })
model-wireframe-title = Wireframe (W), over any view
model-wireframe = Wireframe
model-info-title = Scene information (I)
model-info = Scene information
model-info-close = Close scene information
model-info-close-title = Close (I)
# Scene information panel.
model-info-geometries = Geometries
model-info-materials = Materials
model-info-textures = Textures
model-info-triangles = Triangles
model-info-vertices = Vertices
model-info-units = Units
model-info-in-meters = Sized in meters, from the units the file states
model-units-m = Meters
model-units-cm = Centimeters
model-units-mm = Millimeters
model-units-in = Inches
model-units-ft = Feet
model-units-other = 1 unit = { NUMBER($n, maximumSignificantDigits: 3) } m
model-units-unknown = Not stated
model-info-no-units = This format doesn’t say what its units are
model-info-height = Height
model-info-length = Length
model-info-width = Width
# Sizes in the scene information panel, to three figures. Units: for formats that don't say what their units are.
model-length-units =
    { $n ->
        [one] { NUMBER($n, maximumSignificantDigits: 3) } unit
       *[other] { NUMBER($n, maximumSignificantDigits: 3) } units
    }
model-length-m = { NUMBER($n, maximumSignificantDigits: 3) } m
model-length-cm = { NUMBER($n, maximumSignificantDigits: 3) } cm
model-length-mm = { NUMBER($n, maximumSignificantDigits: 3) } mm
# Notes about textures the model asks for. $name is a file name; $names the first three, separated by commas.
model-missing-one = Texture not found: { $name }
model-missing-some = { $count } textures not found: { $names }
model-missing-more = { $count } textures not found: { $names }…
model-missing-count = { $count } textures not found
model-guessed = Textures matched by name; the file names none.
# Turning a model to face forward and stand up, for every model in its pack (left menu of the 3D viewer).
model-group-facing = Facing
model-facing-turn = Turn a quarter
model-facing-turn-title = Turn the model a quarter turn counterclockwise, seen from above
model-facing-tip = Tip a quarter
model-facing-tip-title = Tip the model's top a quarter turn toward its front, to stand up one lying down
model-facing-save = Use for this pack
model-facing-save-title = Turn every model in { $pack } this way. Their thumbnails are drawn again; downloads stay as they were made.
model-facing-undo = Undo
model-facing-undo-title = Back to how the pack's models are turned
model-facing-saved = Every model in { $pack } now faces this way. Their thumbnails are being drawn again.
model-facing-failed = Couldn't turn the pack's models: { $error }
# The full-screen viewer's key help along the bottom; the words after each key.
model-keys-mouse = Drag to orbit · right-drag to pan · scroll to zoom · double-click to frame
model-key-frame = frame
model-key-reset = reset
model-key-view = view
model-key-wireframe = wireframe
model-key-info = scene information
model-key-textures = textures
model-key-full-res = full-res textures
model-key-light = light
model-key-grid = grid
model-key-background = background
model-key-play = play

## Mesh explorer (ModelExplorer.vue): every model a search found, laid out in rows on a floor in 3D, loaded as the
## camera flies near

explorer-dialog = Mesh explorer: fly among the models in these results
explorer-title = Mesh explorer
explorer-group-view = View
explorer-true-size = True size
explorer-true-size-title = Show each model at its real size in meters, up to 24 m, instead of fitted to its square (T)
explorer-animate = Animate
explorer-animate-title = Play each animated model's first clip (Space)
# Orbit: dragging turns the camera around the selected model (or the floor ahead) instead of looking around.
explorer-orbit = Orbit
explorer-orbit-title = Drag to turn around the selected model instead of looking around (O)
explorer-open = Open
explorer-open-title = Open this model's details (Enter)
# The picked model's width, height and depth, in meters.
explorer-size = { $x } × { $y } × { $z } m
# The picked model's far copy: how many triangles it kept of the model's own, and how long the server took.
explorer-far = Far copy: { $triangles } of { $total } triangles, simplified in { $ms } ms
# On the picked model’s card in the mesh explorer, when it’s showing a far copy and is too big to load in full by itself.
explorer-full = Load full detail
explorer-full-title = Load the whole model in place of its far copy. A big model can take a while, and a lot of memory.
explorer-full-loading = Loading full detail…
explorer-empty = None of these results can be shown in 3D.
# The status line at the top left. $total is how many models the search found that can be shown in 3D.
explorer-hud-loaded =
    { $total ->
        [one] { $loaded } of { $total } model loaded
       *[other] { $loaded } of { $total } models loaded
    }
explorer-hud-loading = { $count } loading
# A far copy: a simpler version of a model, with fewer triangles, that the server makes for detailed models.
explorer-hud-far = Far copies: { $count }, ~{ $ms } ms each
explorer-hud-far-title = Detailed models are drawn from simpler copies the server makes. The time is how long the server took to simplify each, on average.
# A rough estimate of the graphics memory the loaded models take. MB is megabytes.
explorer-hud-memory = ~{ $mb } MB
# How fast the camera flies; $speed is in meters per second.
explorer-hud-speed = Speed { $speed } m/s
# Frames drawn per second; none while nothing moves.
explorer-hud-fps = { $fps } fps
# The key help along the bottom; the words after each key.
explorer-keys-mouse = Click to select · drag to look · middle-drag to pan · Alt-drag to orbit · scroll to move, with the right button held to change speed · double-click to frame · Left + right drag to pan
explorer-key-fly = fly
explorer-key-down-up = down, up
explorer-key-faster = faster
explorer-key-open = open
explorer-key-true-size = true size
explorer-key-orbit = orbit
explorer-key-animate = animate
explorer-key-close = close

## Materials (MaterialViewer.vue, MaterialPreview.vue, materials.ts)

# What each kind of texture map in a material is for.
material-role-base-color = Color
material-role-normal = Normal
material-role-normal-dx = Normal (DirectX)
material-role-roughness = Roughness
material-role-gloss = Gloss
material-role-metalness = Metalness
material-role-ao = Ambient occlusion
material-role-orm = Occlusion, roughness, metal
material-role-mra = Metal, roughness, occlusion
material-role-rma = Roughness, metal, occlusion
material-role-height = Height
material-role-bump = Bump
material-role-cavity = Cavity
material-role-specular = Specular
material-role-opacity = Opacity
material-role-emissive = Emissive
material-role-translucency = Translucency
# The same, as they read in the middle of a sentence, in “Show the { $map } map”, “{ $role } map”,
# “Give { $role } maps a suffix” and the like.
material-role-base-color-name = color
material-role-normal-name = normal
material-role-normal-dx-name = normal (DirectX)
material-role-roughness-name = roughness
material-role-gloss-name = gloss
material-role-metalness-name = metalness
material-role-ao-name = ambient occlusion
material-role-orm-name = occlusion, roughness, metal
material-role-mra-name = metal, roughness, occlusion
material-role-rma-name = roughness, metal, occlusion
material-role-height-name = height
material-role-bump-name = bump
material-role-cavity-name = cavity
material-role-specular-name = specular
material-role-opacity-name = opacity
material-role-emissive-name = emissive
material-role-translucency-name = translucency
material-maps =
    { $count ->
        [one] { $count } map
       *[other] { $count } maps
    }
# The material viewer's dialog name.
material-dialog = View the material { $name }
# After the number of maps; $size is the largest map's size, like "4096 px".
material-up-to = up to { $size }
# After the number of maps; $size is how big one repeat is in reality, like "2 × 2 m".
material-repeat-size = { $size } a repeat
material-shape-sphere = Sphere
material-shape-cube = Cube
material-shape-plane = Plane
# A shape button's tooltip: $shape is its name, $key the key that picks it.
material-shape-title = { $shape } ({ $key })
material-group-shape = Shape
material-group-tiling = Tiling
material-real-title = Real size: one repeat is { $size }, the sphere 2 m across (T cycles)
material-repeat-title = Repeat { $n }× (T cycles)
# The tiling button that shows the material at its real size.
material-real = Real
# A tiling button: the map repeats $n times.
material-repeat = { $n }×
material-height-title = How far the height map pushes the surface
material-height = Height
material-height-strength = Height strength
material-loading = Loading material…
material-show-failed = Couldn't show this material: { $error }
material-preview-failed = Couldn't preview this material: { $error }
material-group-maps = Maps
# A map's button; $map is its kind in lower case, like "roughness".
material-map-show = Show the { $map } map
material-map-hide = Hide the { $map } map
material-map-unused = Not used by the preview
material-open-full-screen = Open the full-screen material viewer
material-keys-mouse = Drag to orbit · right-drag to pan · scroll to zoom · click a map to switch it off
material-key-shape = shape
material-key-tiling = tiling
material-key-turn = turn

## theme.ts

# Theme names in Settings → Appearance and the command palette.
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
# A few words on how each theme feels, under its name in Settings → Appearance.
theme-light-slate-blurb = Cool blue-gray
theme-light-paper-blurb = Plain neutral gray
theme-light-linen-blurb = Warm cream, amber
theme-light-sage-blurb = Soft green
theme-light-lilac-blurb = Pale violet
theme-light-blush-blurb = Dusty rose
theme-light-sky-blurb = Clear sky blue
theme-light-mint-blurb = Cool aqua mint
theme-light-apricot-blurb = Soft peach, orange
theme-light-lemon-blurb = Pale yellow, ochre
theme-dark-graphite-blurb = Neutral gray, no tint
theme-dark-slate-blurb = Blue-gray
theme-dark-obsidian-blurb = Near black, for OLED
theme-dark-ember-blurb = Warm charcoal, amber
theme-dark-moss-blurb = Forest green-black
theme-dark-aubergine-blurb = Plum-black, lilac
theme-dark-oxblood-blurb = Wine-black, coral
theme-dark-midnight-blurb = Deep navy, sky blue
theme-dark-lagoon-blurb = Deep teal, aqua
theme-dark-neon-blurb = Near black, hot pink

## texnames.ts

# What's wrong with a texture naming pattern (Settings → Downloads). {name}, {map} and {size} are placeholders people type, kept as they are.
texnames-needs-map = The pattern needs { "{" }map{ "}" }, or every map of a material would get the same name
texnames-placeholders = The pattern can use { "{" }name{ "}" }, { "{" }map{ "}" } and { "{" }size{ "}" }
texnames-bad-characters = Names can’t have < > : " / \ | ? or *
# $role is the kind of map in lower case, like “normal” or “base color”.
texnames-no-suffix = Give { $role } maps a suffix
# $role is the kind of map in lower case, like “normal” or “base color”.
texnames-bad-suffix = The suffix for { $role } maps can’t have < > : " / \ | ? or *
# $slot is a slot below, like “Clearcoat normal”.
texnames-slot-no-suffix = Give “{ $slot }” a suffix
# $slot is a slot below, like “Clearcoat normal”.
texnames-slot-bad-suffix = The suffix for “{ $slot }” can’t have < > : " / \ | ? or *
texnames-ending-missing = Each ending of your own needs the ending to look for
texnames-ending-bad = Endings of your own can’t have < > : " / \ | ? or *
# $ending is what someone typed, like “_diff”.
texnames-ending-twice = { $ending } is in your endings twice
# The slots a glTF material has for a texture beyond the kinds of map: core glTF and its KHR_materials extensions.
texnames-slot-metallic-roughness = Metal and roughness
texnames-slot-specular-color = Specular color
texnames-slot-specular-glossiness = Specular and glossiness
texnames-slot-clearcoat = Clearcoat
texnames-slot-clearcoat-roughness = Clearcoat roughness
texnames-slot-clearcoat-normal = Clearcoat normal
texnames-slot-sheen-color = Sheen color
texnames-slot-sheen-roughness = Sheen roughness
texnames-slot-transmission = Transmission
texnames-slot-thickness = Thickness
texnames-slot-diffuse-transmission = Diffuse transmission
texnames-slot-diffuse-transmission-color = Diffuse transmission color
texnames-slot-iridescence = Iridescence
texnames-slot-iridescence-thickness = Iridescence thickness
texnames-slot-anisotropy = Anisotropy

## storeFormats.ts

# The fields of the format wizard's form (Settings → Store files), each with a hint on what to pick in the file.
storefiles-field-title = Title
storefiles-field-title-hint = The listing’s exact title. It names the pack, and without it the file is skipped.
storefiles-field-seller = Seller
storefiles-field-seller-hint = Who made or sells it.
storefiles-field-license = License
storefiles-field-license-hint = As the file writes it, like CC-BY-4.0.
storefiles-field-url = Store page
storefiles-field-url-hint = The listing’s address, starting http:// or https://.
storefiles-field-words = Tags
storefiles-field-words-hint = Words to tag it with. Comma-separated values are split.
storefiles-field-type = Kind
storefiles-field-type-hint = What it is, like “3D model” or “surface”. Also a tag.
storefiles-field-colors = Colors
# “color:” is the tag prefix, kept as it is.
storefiles-field-colors-hint = Its colors, as color: tags.
storefiles-field-id = Store id
storefiles-field-id-hint = The store’s id for it: letters, digits, _ or -.
storefiles-field-origin = Made in
storefiles-field-origin-hint = Where it was made or scanned, for the description.
storefiles-field-size = Size
storefiles-field-size-hint = How big it is, in words, for the description.
# The fields again, as they read in the middle of the format wizard’s “Click the { $field } in the file.”
storefiles-field-title-name = title
storefiles-field-seller-name = seller
storefiles-field-license-name = license
storefiles-field-url-name = store page
storefiles-field-words-name = tags
storefiles-field-type-name = kind
storefiles-field-colors-name = colors
storefiles-field-id-name = store id
storefiles-field-origin-name = made in
storefiles-field-size-name = size

## StoreFormatsPanel.vue

storefiles-load-failed = Couldn't load the store file formats: { $error }
# $name is the format's name.
storefiles-remove-title = Remove { $name }?
# $file is the format's file name.
storefiles-remove-body = { $file } is deleted from the data folder. Packs already read with it keep what it read.
storefiles-remove = Remove
storefiles-removed = Removed { $name }.
storefiles-remove-failed = Couldn't remove { $name }: { $error }
storefiles-unread = Files Hoard doesn’t read
storefiles-loading = Loading…
storefiles-unread-none = None: no file in the library looks like an unread store’s.
storefiles-unread-what = Files in more than one pack, or named like a store’s, that no format reads.
# How many packs an unread file is in.
storefiles-unread-packs =
    { $count ->
        [one] { $count } pack
       *[other] { $count } packs
    }
# $pack names one pack the file is in.
storefiles-unread-example = e.g. { $pack }
storefiles-teach = Teach Hoard this file
storefiles-formats = Formats
storefiles-formats-what = Yours are tried first and take the place of a built-in one of the same name.
# Around the folder the formats are kept in: “They’re kept in <folder>.”
storefiles-dir-before = They’re kept in
storefiles-dir-after = .
# Whether a format is one you made or came with Hoard.
storefiles-yours = Yours
storefiles-built-in = Built in
storefiles-edit = Edit
storefiles-start-from = Start from this

## TagsPanel.vue

tags-load-failed = Couldn't load the tags: { $error }
# Confirming a rename; $tag is the tag's current name.
tags-rename-title = Rename { $tag }?
tags-merge-title = Merge { $count } tags?
# $count is how many assets have the tag, $into the new name.
tags-rename-body = Its { $count } assets get { $into } instead, and the taggers use the new name from now on.
# $tags lists the tags merged, $into the name they become, $count how many assets at most have them.
tags-merge-body = { $tags } become { $into } on up to { $count } assets. The taggers use { $into } from now on.
tags-rename = Rename
tags-merge = Merge
# After a merge or rename: $count assets, $into the tag they have now.
tags-merged =
    { $count ->
        [one] { $count } asset now tagged { $into }
       *[other] { $count } assets now tagged { $into }
    }
tags-merge-failed = Couldn't merge: { $error }
tags-forget-failed = Couldn't change that: { $error }
tags-find = Find tags
# “set:” is a tag prefix, kept as it is.
tags-find-placeholder = Find tags, e.g. rock or set:
tags-sort = Order
tags-sort-count = Most used
tags-sort-name = A–Z
# How many tags the list shows.
tags-count =
    { $count ->
        [one] { $count } tag
       *[other] { $count } tags
    }
# The list stops at 2000 tags; the + says there are more.
tags-count-more = { $count }+ tags
tags-what = Pick tags that mean the same thing and merge them, or pick one to rename it.
tags-new-name = New name
tags-merge-into = Merge into
# Around the name a tag is saved as, after it's tidied up: “Saved as <name>”.
tags-saved-as-before = Saved as
tags-saved-as-after = { "" }
tags-cancel = Cancel
tags-loading = Loading…
tags-none = No tags.
# $text is what was typed in the search box.
tags-none-containing = No tags containing “{ $text }”.
tags-browse-title = Browse assets tagged { $tag }
tags-browse = Browse
tags-merged-heading = Merged tags
tags-merged-what = When the taggers come up with one of these old names, the asset gets the tag it was merged into.
tags-allow-old = Allow the old name again
# Settings → Tags: pairs of tags in use that are probably one, the less used offered for merging into the more.
tags-lookalike-heading = Tags that look alike
tags-lookalike-what = A plural, the same words run together, one letter off, or a word that's also a tag with a namespace (red and color:red). Merging keeps the more used name, or the namespaced one, and the taggers use it from then on.
# $other is the less used tag, $keep the one it would merge into.
tags-lookalike-merge-title = Merge { $other } into { $keep }
tags-lookalike-apart = Different
# $a and $b are the two tags.
tags-lookalike-apart-title = { $a } and { $b } mean different things: stop offering to merge them
# On a tag's page: $alias is an old name merged into $tag.
tag-page-alias-remove = Forget the old name { $alias }: the taggers may give it again instead of { $tag }
# A tag's own page, above the results while that one tag is browsed. How many assets have it.
tag-page-count =
    { $count ->
        [one] { $count } asset
       *[other] { $count } assets
    }
# Old names merged into the tag ($names, separated by commas).
tag-page-aliases =
    { $count ->
        [one] Old name: { $names }
       *[other] Old names: { $names }
    }
# Before an editor's list of a tag's old names, each with a button to forget it.
tag-page-aliases-label =
    { $count ->
        [one] Old name:
       *[other] Old names:
    }
# Browsing a tag that was merged into another.
tag-page-merged = { $tag } was merged into { $into }.
tag-page-show = Show { $tag }
# Shown to people who edit when the tag says nothing yet; clicking it lets them write what it means.
tag-page-describe = Say what this tag means…
tag-page-describe-label = What this tag means
tag-page-describe-placeholder = What it's for, what belongs under it. Enter saves.
tag-page-describe-edit = Click to change
tag-page-description-saved = Saved what the tag means
# The tag's picture: one of its assets stands for it.
tag-page-picture = Pick a picture for this tag
tag-page-picture-help = Pick one of its assets to stand for it
tag-page-picture-nothing = None of the assets shown has a picture.
tag-page-picture-none = No picture
tag-page-picture-saved = Picture set
tag-page-picture-removed = Picture taken off
tag-page-rename = Rename…
tag-page-rename-title = Give it a new name, or the name of another tag to merge it into that one
tag-page-rename-label = New name
tag-page-save-failed = Couldn't save the tag: { $error }
# Above a tag's name on its page: the broader tags it goes under, each a link.
tag-page-under = Under
tag-page-parent-add = Put under…
tag-page-parent-add-title = Put this tag under a broader one: searching that one finds these too
tag-page-parent-placeholder = A broader tag, like vehicle
# The × beside a broader tag on a tag's page.
tag-page-parent-remove = Take { $tag } out from under { $parent }
tag-page-parent-saved = { $tag } is now under { $parent }
tag-page-parent-removed = { $tag } is no longer under { $parent }
# Before the narrower tags on a tag's page, each a link with how many assets have it.
tag-page-narrower = Narrower:
tag-page-narrower-title = Searching { $tag } finds these too
# Settings → Tags: the tags put under broader ones, as a tree.
tags-tree-heading = Broader and narrower
tags-tree-what = Put a tag under a broader one, here or on its tag page, and searching the broader one finds everything under it too.
tags-tree-none = Nothing is under anything yet. Try putting car under vehicle.
tags-tree-tag-label = Tag to put under a broader one
tags-tree-tag-placeholder = A tag, like car
tags-tree-goes-under = goes under
tags-tree-parent-label = Broader tag
tags-tree-put = Put under

## LibraryStats.vue

# Where tags came from (Settings → Library → Tagging).
stats-source-human = Added by people
stats-source-ai = Suggested by AI
stats-source-rule = Built-in rules
stats-source-meta = From the files
# The totals at the top of Settings → Library.
stats-assets = Assets
stats-packs = Packs
stats-on-disk = On disk
stats-duplicates-title = { $count } files are byte-identical copies of others and are stored once
stats-saved-dedup = Saved by de-duplication
stats-distinct-tags = Different tags
stats-archive = In the archive
stats-load-failed = Couldn't load the details: { $error }
stats-counting = Counting…
# When the library report shown was made: $time is a date and time.
stats-as-of = As of { $time }
# A newer library report is being made and will replace the one shown.
stats-updating = Updating…
stats-by-kind = Space by kind
# A bar's tooltip: $name is a kind of asset or a file extension, $count how many files, $size how much space.
stats-files-size = { $name }: { $count } files, { $size }
stats-months = Added in the last year
# A month's column: $month is the month and year, $count the assets added, $size how big they are.
stats-month = { $month }: { $count } assets, { $size }
stats-tagging = Tagging
stats-tagged = Tagged
stats-untagged = { $count } with no tags
stats-described = Described
stats-described-assets = { $count } assets
stats-human-edited = Edited by hand
# Under the number of assets edited by hand.
stats-human-edited-unit =
    { $count ->
       *[other] assets
    }
# How many different tags came from a source.
stats-source-different = { $count } different
stats-most-used = Most used
stats-show-tag = Show the { $tag } assets
stats-file-types = File types
stats-biggest-packs = Biggest packs
stats-browse-pack = Browse { $name }
stats-largest-files = Largest files
stats-open-file = Open { $name }
stats-empty = Nothing in the library yet. Add a pack and its numbers show up here.

## HoardPanel.vue

hoard-title = Your hoard
hoard-what = Every asset in the library is a piece of treasure, and its kind decides which. Collect what’s new to add it to your pile.
hoard-sign-in = Sign in to collect a hoard of your own.
hoard-new = New loot to collect: { $count }
hoard-none-new = Nothing new to collect.
hoard-collect = Collect
hoard-unavailable = This browser can’t draw the hoard: { $error }
hoard-collect-failed = Couldn’t record what you collected: { $error }
hoard-arcade = Arcade screen
hoard-full-screen = Full screen
hoard-leave-full-screen = Leave full screen
# The picture's text alternative: $count is how many pieces of treasure the pile holds.
hoard-label = A dragon guarding its hoard. Treasure: { $count }
# The kinds of treasure in the hoard, each standing for some kinds of asset.
hoard-gold = Gold
hoard-gems = Gems
hoard-books = Books
hoard-weapons = Weapons
hoard-bones = Bones
hoard-tablets = Rune tablets
hoard-paintings = Paintings
hoard-potions = Potions

## UpdatesPanel.vue

updates-saved = Hoard will call it when an update is ready
updates-saved-none = No address to call
# Before a colon and the error.
updates-save-failed = Couldn't save
# $result is the HTTP status the address answered with.
updates-call-answered = It answered { $result }
updates-call-refused = It didn't take the request: { $result }
# Before a colon and the error.
updates-call-failed = Couldn't call it
# The last call to the update address: $when is the date and time, $version the release, $result what it answered.
updates-called = Called { $when } for { $version }: { $result }
updates-called-failed = Called { $when } for { $version }: { $result }. Hoard tries again in an hour.
updates-latest = Hoard { $version } is the latest release.
updates-out = Hoard { $version } is out.
updates-out-idle = Hoard { $version } is out; calling within a couple of minutes, while nothing is going on.
# What's still going on, listed in $work (like “Backup, 3 jobs waiting, 1 upload”).
updates-out-busy = Hoard { $version } is out; waiting until nothing is going on ({ $work }).
# Further tasks under way besides the two named.
updates-busy-more = { $count } more
updates-busy-jobs =
    { $count ->
        [one] { $count } job waiting
       *[other] { $count } jobs waiting
    }
updates-busy-uploads =
    { $count ->
        [one] { $count } upload
       *[other] { $count } uploads
    }
# Between the items of the list in updates-out-busy.
updates-list-separator = ,{ " " }
updates-what = When a new release is out, Hoard can call an address once nothing is going on (no uploads, jobs, conversions or maintenance), so whatever updates its container doesn’t restart it mid-upload. It sends a POST with the release in a JSON body. This needs the release check above.
updates-url = Address to call
updates-url-placeholder = None (e.g. http://watchtower:8080/v1/update?container=hoard&async=true)
updates-auth = Authorization
updates-auth-saved = Saved (type to replace)
# “Bearer my-token” is an example of the header's value.
updates-auth-placeholder = None (e.g. Bearer my-token)
updates-remove = Remove
updates-save = Save
updates-call-now-title = Whatever it's wired to runs
updates-call-now = Call it now
updates-what-calls = What can it call?
# The pieces of “Watchtower’s HTTP API: <address>, with Bearer and the token from WATCHTOWER_HTTP_API_TOKEN (its update endpoint switched on).” The parts in between are code, kept as they are; mind the spaces at the ends.
updates-watchtower = Watchtower’s HTTP API
updates-watchtower-at = :{ " " }
updates-watchtower-with = , with{ " " }
updates-watchtower-token = { " " }and the token from{ " " }
updates-watchtower-its = { " " }(its{ " " }
updates-watchtower-endpoint = { " " }endpoint switched on).
updates-portainer = A Portainer webhook
updates-portainer-rest = { " " }on Hoard’s stack or container, with re-pull image on. The token is in the URL.
# The pieces of “A script on the host behind a webhook listener (such as adnanh/webhook) that runs docker compose pull && docker compose up -d.”
updates-script = A script on the host
updates-script-listener = { " " }behind a webhook listener (such as{ " " }
updates-script-runs = ) that runs{ " " }
updates-script-end = .
updates-others = Home Assistant, n8n
updates-others-rest = { " " }or anything else that takes a webhook.
# The pieces of “Or skip the address: a script with an access token can poll GET /api/admin/update until update is set and idle is true, then pull and restart Hoard.” GET /api/admin/update, update and idle are code.
updates-poll-before = Or skip the address: a script with an access token can poll{ " " }
updates-poll-until = { " " }until{ " " }
updates-poll-and = { " " }is set and{ " " }
updates-poll-after = { " " }is true, then pull and restart Hoard.

## MaintenancePanel.vue

# Before a colon and the error.
maintenance-load-failed = Couldn't load Maintenance
maintenance-reanalyze-title = Re-analyze every pack?
maintenance-reanalyze-body = Every file is read again, which can take a long while on a big library; packs show as working until it’s their turn. Your own names, tags and notes stay.
maintenance-reanalyze-confirm = Re-analyze
maintenance-gc-title = Delete unused files?
maintenance-gc-body = Stored files that nothing in the library points at are deleted for good. Packs in the archive keep theirs.
maintenance-gc-confirm = Delete them
# Before a colon and the error; $task is the task's name.
maintenance-start-failed = Couldn't start “{ $task }”
# When a task started or finished.
maintenance-just-now = just now
maintenance-minutes-ago = { $count } min ago
maintenance-hours-ago = { $count } h ago
# How long a past run took.
maintenance-took-seconds = { $count } s
maintenance-took-minutes = { $count } min
# $hours is already written with one decimal, like 1.5.
maintenance-took-hours = { $hours } h
maintenance-loading = Loading…
maintenance-running = Running…
maintenance-starting = Starting…
maintenance-run = Run
maintenance-stop = Stop
maintenance-stopping = Stopping…
maintenance-stop-failed = Couldn't stop “{ $task }”
# Under a running task: $detail is what it's doing, $when when it started (like “just now” or “5 min ago”).
maintenance-started = { $detail } · started { $when }
# What a running task is doing before it says.
maintenance-starting-detail = Starting
# For screen readers, before a run's summary.
maintenance-finished = Finished:{ " " }
maintenance-failed = Failed:{ " " }
maintenance-never-run = Never run
maintenance-history = Past runs
maintenance-col-task = Task
maintenance-col-finished = Finished
maintenance-col-took = Took
maintenance-col-result = Result
# The pieces of “Backups and the damage check can also be run from a script: POST /api/admin/backup, /api/admin/scrub and /api/admin/gc. Those runs show up here too.” The addresses are kept as they are; mind the spaces at the ends.
maintenance-script-before = Backups and the damage check can also be run from a script:{ " " }
maintenance-script-comma = ,{ " " }
maintenance-script-and = { " " }and{ " " }
maintenance-script-after = . Those runs show up here too.

## SettingsPage.vue

settings-title = Settings
settings-loading = Loading…
# The box above the list of Settings pages that finds settings, and what it says when none has the words.
settings-find = Find a setting
settings-find-none = No setting matches “{ $query }”.
# Before a colon and the error.
settings-load-failed = Couldn't load the settings: { $error }
# The pages down the side of Settings, each with the sentence under its heading.
settings-page-appearance = Appearance
settings-page-appearance-blurb = Language, themes, text size and spacing, and what the tiles and the top bar show. Saved in this browser only.
settings-page-dragon = Dragon
settings-page-dragon-blurb = Your dragon’s hoard: every asset in the library is a piece of its treasure.
settings-page-library = Library
settings-page-library-blurb = What’s in the hoard: how big it is, what it’s made of, how it grew and how well it’s tagged. Archived things aren’t counted.
settings-page-copies = Near copies
settings-page-copies-blurb = Files that are the same picture, sound or model at another size, rate or format, the most space taken first. The best of each set is marked; nothing is deleted.
copies-loading = Looking for near copies…
# Shown under the list while the sets are worked out again because the library changed; the list is swapped when done.
copies-refreshing = The library has changed since these were found. Looking again…
copies-none = No near copies: every picture, sound and model is only here once.
copies-load-failed = Couldn’t list near copies: { $error }
copies-sum =
    { $count ->
        [one] One set of near copies. The copies that aren’t the best take { $size }.
       *[other] { $count } sets of near copies. The copies that aren’t the best take { $size }.
    }
copies-set = Set { $n }
copies-set-wasted = { $size } in the copies that aren’t the best
copies-more = Show more ({ $count } left)
settings-page-tags = Tags
settings-page-tags-blurb = Every tag in the library. Merge ones that mean the same thing, or rename one; the taggers use the new name from then on.
settings-page-store-files = Store files
settings-page-store-files-blurb = The files stores put beside their art, which Hoard reads to name packs and credit their makers. Teach it ones it doesn’t know, and share what you taught it.
settings-page-locations = Library locations
settings-page-locations-blurb = The folders on the server that hold the library: ones Hoard keeps files in, and folders of packs it indexes where they are.
settings-page-locations-blurb-desktop = The folders that hold the library: ones Hoard keeps files in, and folders of packs it indexes where they are.
settings-page-tools = Tools
settings-page-tools-blurb = Outside programs Hoard uses to convert and read files.
settings-page-ai = AI tagging
settings-page-ai-blurb = An AI model names, describes and tags new packs, on top of the built-in rules. Its tags are marked as suggested.
settings-page-search-blurb = Search pictures by what they show and sounds by what they sound like, not only by their names, and find things that are alike in kind, not only in color.
settings-page-search-tab = Search
settings-page-adding = Adding packs
settings-page-adding-blurb = What Hoard does with a pack when it’s added, besides reading and tagging it.
settings-page-downloads = Downloads
settings-page-downloads-blurb = How files are named in what Hoard sends: downloads, zips, the hoard tool and AI assistants. Files in the library stay as they are.
settings-page-account = Account
settings-page-account-blurb = Your password, the other people who can sign in, and access tokens for scripts and other programs.
settings-page-auth = Authentication
settings-page-auth-blurb = How people sign in: Hoard’s own accounts, an LDAP directory, Microsoft Active Directory or an OAuth provider, how long sessions last, and which groups get which role.
settings-page-connection = Connection
settings-page-connection-blurb = How browsers and apps reach Hoard: the address it’s known by, and HTTPS, which some browser features need.
settings-page-performance = Performance
settings-page-performance-blurb = How hard the server works, how thumbnails are made and kept, and the most it takes in.
settings-page-performance-blurb-desktop = How hard Hoard works, how thumbnails are made and kept, and the most it takes in.
settings-page-issues = Issues
settings-page-issues-blurb = What went wrong opening or processing files: archives that wouldn’t unpack, files that couldn’t be read, jobs that failed. Try them again once the cause is fixed, or dismiss them.
settings-page-maintenance = Maintenance
settings-page-maintenance-blurb = Back up, check for damage and tidy up. One of each runs at a time, and you can leave this page while they do.
settings-page-experimental = Experimental
settings-page-experimental-blurb = Features still being worked on, to try before they’re on for everyone.
# Settings › Experimental: features still being worked on, which each browser can turn on for itself.
experiments-what = Each is off until you turn it on here, and may change or go away before it’s on for everyone. What you turn on is saved in this browser only.
experiments-none = Nothing to try just now.
# A far copy: a simpler version of a model, with fewer triangles, that the server makes on the fly.
experiment-far-copies = Far copies in the mesh explorer
experiment-far-copies-what = Detailed models come as simpler copies the server makes on the fly, so more of a search shows sooner. Picking one loads it in full if it’s small enough; a bigger one has a button for that.
experiment-tile-spin = Turn tiles under the pointer
experiment-tile-spin-what = Rest the pointer on a model’s or material’s tile for a moment, then move it across: the model or sphere turns as it goes.
news-vertex-colors-title = Vertex-painted models show their colors
news-vertex-colors-body = Models painted through their vertex colors (glTF’s COLOR_0), as many low-poly models are, now show their paint in thumbnails and measured views instead of a white shape, and searching by color finds them. Thumbnails made before are drawn again in the background.
news-unreal-cache-title = Unreal’s cache files are left out
news-unreal-cache-body = Unreal packs often carry Unreal Editor’s cache of prepared data (.ddp files), gigabytes that Unreal makes again from the pack. Hoard now leaves them out of new packs. To keep them, turn on Keep Unreal’s cache files in Adding packs.
news-motion-2d-title = 2D animations move on their tiles
news-motion-2d-body = With moving thumbnails on, Spine and DragonBones skeletons, Lottie animations, Aseprite files and sprite sheets play a short loop while you point at their tiles, as 3D animations do. Your browser records each one’s loop when you open it, or a whole pack’s with Make thumbnails in this browser.
news-kiwicat-options-title = Kiwicat models keep their import options
news-kiwicat-options-body = The import options file beside a Kiwicat model (crate.glb.import) now goes with it in downloads and bundles. Its details list the options, and its size is shown at the scale they set. Watched folders pick them up on their next scan; uploaded packs need importing again.
news-spine-skel-title = Play Spine 4.2 .skel files
news-spine-skel-body = Import the skeleton with its atlas and images. Open its details to switch skins and play animations.
news-unknown-materials-title = Find models missing their materials
news-unknown-materials-body = A model slot whose material Hoard couldn’t find, or that an exporter filled with a stand-in such as lambert1, is now drawn in a gray checker, as Unreal draws an empty slot, instead of plain white. Search for material:unknown to find them all.
news-db-log-limit-title = A quicker library during long imports
news-db-log-limit-body = Hoard's database log no longer grows to gigabytes while Hoard is busy, which slowed every page down. It's emptied once it passes a size you can set in Performance.
news-workers-free-memory-title = Leave memory for other work
news-workers-free-memory-body = Hoard can start more jobs at once only while there’s memory to spare. In Performance, set how many it may run and how much memory must be free to start each one past the first: it does more while the computer is idle and holds back while you’re using it.
news-cache-limit-title = A limit on Hoard's cache
news-cache-limit-body = Hoard's cache, Unreal Editor included, stays under a limit you set in Performance: 200 GB to start with. At the limit, or when the disk or memory runs out, Hoard stops starting new work and keeps everything queued, instead of failing pack after pack. Unreal conversions also have their own limit there, one at a time to start with.
news-songs-title = Songs in several parts
news-songs-body = Music that comes as an intro, a loop, an instrumental version or separate layers shows as one song. Play its sections without gaps, keep the loop going, and switch versions mid-song. Put a wrong part right in its details, or pick sounds and group them yourself.
news-unreal-materials-title = Unreal models in their own materials
news-unreal-materials-body = Models exported from Unreal packages show their materials, in thumbnails and in the 3D viewer. Each part wears its own, with leaves cut out and smoke see-through. Models already in your library are redrawn by themselves.
news-fab-licenses-title = Fab packs that explain themselves
news-fab-licenses-body = A pack downloaded with JamFabSync takes its name, seller, license, store page and tags from the Fab listing saved with it. Add its folder again after an update and it goes into the same pack. In a project that isn’t made with Unreal, the “hoard credits” command warns about packs licensed for Unreal Engine only.
news-tile-spin-title = { experiment-tile-spin }
news-tile-spin-body = { experiment-tile-spin-what }
settings-page-about = About
settings-page-about-blurb = What Hoard is, which version this is, and the work of others it’s made with.
# Shown on a reset button and in the note after a reset: what a setting goes back to.
settings-the-default = the default
settings-default-on = on
settings-default-off = off
settings-default-auto = automatic
# The note after an option is saved: $name is the option, $value what it's now set to.
settings-option-saved = { $name }: { $value }
settings-back-to-default = Back to the default
settings-save = Save
settings-use = Use
# A status: the feature is switched off.
settings-status-off = Off

## SettingsPage.vue: Appearance

settings-themes = Themes
settings-look-light = Light
settings-look-dark = Dark
# The group of light or dark themes, for screen readers.
settings-look-group =
    { $scheme ->
        [light] Light theme
       *[dark] Dark theme
    }
# While you look at the other scheme's themes. $preview is the scheme shown, $used the one in use; $system is yes when it follows the system.
settings-preview =
    Showing the { $preview ->
        [light] light
       *[dark] dark
    } theme so you can see it. You're using { $used ->
        [light] light
       *[dark] dark
    }{ $system ->
        [yes] { " " }(following the system)
       *[other] { "" }
    }, and it comes back when you leave this page.
settings-preview-back =
    Back to { $used ->
        [light] light
       *[dark] dark
    }
settings-look-hint = Switch between light and dark (or follow the system) from the top bar.

## SettingsPage.vue: Tools

settings-blender-what = Converts .blend and .abc models to glTF in the background, so they get thumbnails and a 3D preview. Packs added while it was off are converted once it’s ready.
settings-blender-download = Uses an installed Blender, or downloads Blender 4.5 LTS (about 400 MB) from a blender.org mirror.
settings-ffmpeg-what = Encodes MP3, OGG and Opus downloads, and reads audio Hoard can’t decode itself (AAC, M4A, WMA, …).
settings-ffmpeg-download = Uses a system ffmpeg with the right encoders, or downloads a static build (about 80 MB).
# $tool is Blender or ffmpeg.
settings-tool-reset = { $tool }: back to the default
settings-tool-no-download = Uses an installed { $tool }. There’s no build to download for this machine, so install it or give its path.
settings-tool-path = { $tool } program path
# How a tool is found.
settings-mode-off = Off
settings-mode-auto = Automatic
settings-mode-path = This program
settings-tool-looking = Looking…
settings-tool-downloading = Downloading… progress is in the activity indicator
# $detail is what the server found, like a version and path.
settings-tool-ready = Ready: { $detail }
settings-soundfont = MIDI SoundFont
settings-soundfont-what = The instruments MIDI files are played and converted with.
settings-soundfont-file = SoundFont file
settings-soundfont-placeholder = Found on the server, or built-in
settings-soundfont-placeholder-desktop = Found on this computer, or built-in
settings-soundfont-default = found on the server, or built-in
settings-soundfont-default-desktop = found on this computer, or built-in
settings-soundfont-send = Choose a file…
settings-soundfont-sent = MIDI plays with { $name } now

## SettingsPage.vue: Image search

settings-clip-heading = Search by what pictures show
settings-clip-reset = Image search: back to the default
settings-clip-saved-on = Image search: on
settings-clip-saved-off = Image search: off
settings-clip-what = Type what you’re after (“mossy rock”, “sci-fi door”, “wooden barrel”) and pictures that show it turn up beside names that have the words. “More like this” finds things of the same kind, not only the same colors.
settings-clip-toggle = Turn on image search
# $size is the model's download size in MB.
settings-clip-hint = Uses Google’s SigLIP 2 model, run on this server’s processor: nothing leaves it. Turning it on downloads the model ({ $size } MB) from Hugging Face, then learns every picture in the background at low priority. It takes 350 to 750 MB of memory while it works or someone searches. Turning it off deletes the model and keeps what it learned, for next time.
settings-clip-hint-desktop = Uses Google’s SigLIP 2 model, run on this computer’s processor: nothing leaves it. Turning it on downloads the model ({ $size } MB) from Hugging Face, then learns every picture in the background at low priority. It takes 350 to 750 MB of memory while it works or you search. Turning it off deletes the model and keeps what it learned, for next time.
settings-clip-looking = Looking for the model…
settings-clip-downloading = Downloading the model… progress is in the activity indicator
settings-clip-ready-empty = Ready. Pictures are learned as packs are added.
settings-clip-ready-all =
    { $count ->
       *[other] Ready: knows all { $count } pictures
    }
settings-clip-learning = Ready: learning pictures, { $done } of { $total } so far
settings-clip-relearning = Until the new model has learned every picture, searches use what the old one learned.
# $detail is why, from the server.
settings-clip-unavailable = Couldn’t get the model: { $detail }. Trying again every hour.
settings-clip-where = Runs on
settings-clip-here = This server: nothing leaves it
settings-clip-here-desktop = This computer: nothing leaves it
settings-clip-hosted = A hosted service
# $service is the hosted service (Voyage AI, Cohere, Jina AI).
settings-clip-hosted-warning = Pictures leave this server. A thumbnail of every picture in the library, and the words of every image search, are sent to { $service }, which charges for them and keeps them as its terms say.
settings-clip-hosted-warning-desktop = Pictures leave this computer. A thumbnail of every picture in the library, and the words of every image search, are sent to { $service }, which charges for them and keeps them as its terms say.
settings-clip-hosted-hint = Nothing is downloaded or run here: the service learns every picture, a batch at a time. Another service or model learns them all again, and what each one learned is kept, for switching back.
settings-clip-saved-here = Image search: runs on this server
settings-clip-saved-here-desktop = Image search: runs on this computer
# $service is the hosted service.
settings-clip-saved-hosted = Image search: runs on { $service }
# $service is the hosted service; $detail is why, from the server.
settings-clip-hosted-unavailable = Couldn’t use { $service }: { $detail }. Trying again every hour.
settings-clap-heading = Search by what sounds sound like
settings-clap-reset = Sound search: back to the default
settings-clap-saved-on = Sound search: on
settings-clap-saved-off = Sound search: off
settings-clap-what = Type what you’re after (“distant thunder”, “glassy UI blip”, “footsteps on gravel”) and sounds that sound like it turn up beside names that have the words.
settings-clap-toggle = Turn on sound search
# $size is the model's download size in MB.
settings-clap-hint = Uses LAION’s CLAP model, run on this server’s processor: nothing leaves it. Turning it on downloads the model ({ $size } MB) from Hugging Face, then listens to the start of every sound in the background at low priority. It takes up to about 1 GB of memory while it works or someone searches. Turning it off deletes the model and keeps what it learned, for next time.
settings-clap-hint-desktop = Uses LAION’s CLAP model, run on this computer’s processor: nothing leaves it. Turning it on downloads the model ({ $size } MB) from Hugging Face, then listens to the start of every sound in the background at low priority. It takes up to about 1 GB of memory while it works or you search. Turning it off deletes the model and keeps what it learned, for next time.
settings-clap-ready-empty = Ready. Sounds are learned as packs are added.
settings-clap-ready-all =
    { $count ->
       *[other] Ready: knows all { $count } sounds
    }
settings-clap-learning = Ready: learning sounds, { $done } of { $total } so far

## SettingsPage.vue: AI tagging

settings-ai-service = Service
# Services in the list; the others are product names.
settings-ai-off = Off
settings-ai-off-hint = Packs are tagged with the built-in rules only.
settings-ai-local = Local model
settings-ai-local-hint = The llm service in Hoard’s compose file (or cargo xtask llm). Download a model below; it runs on this machine and nothing leaves it.
settings-ai-chatgpt = ChatGPT plan
settings-ai-chatgpt-hint = Uses your ChatGPT Go, Plus, Pro or Business plan instead of an API key.
settings-ai-openrouter-hint = One key for hundreds of hosted models, some of them free. Models that take images are marked.
settings-ai-openai-hint = Hosted by OpenAI.
settings-ai-anthropic-hint = Hosted by Anthropic, through its OpenAI-compatible endpoint.
settings-ai-gemini-hint = Hosted by Google, through its OpenAI-compatible endpoint.
settings-ai-ollama-hint = An Ollama server you run. Change the address if it isn’t a container called ollama.
settings-ai-custom = Other (OpenAI-compatible)
settings-ai-custom-hint = Anything that speaks the OpenAI chat API: LM Studio, vLLM, llama.cpp, LiteLLM, …
settings-ai-connecting = Connecting…
settings-ai-connected =
    { $count ->
        [one] Connected · { $count } model
       *[other] Connected · { $count } models
    }
settings-ai-connected-none = Connected, but it lists no models; type the model’s name
settings-chatgpt-connected-none = Connected; type the model’s name
# After a model's name in the list of models.
settings-ai-takes-images = takes images
# The note after saving: $service is the service or model chosen.
settings-ai-saved = AI tagging: { $service }
settings-ai-saved-off = AI tagging is off
settings-ai-reset = AI tagging: back to the default
# The status line: $service is the service, $model the model.
settings-ai-on = On: { $service } · { $model }
settings-ai-url = Address
settings-ai-key = API key
settings-ai-key-saved = Saved (type to replace)
settings-ai-key-paste = Paste your key
settings-ai-key-optional = None (optional)
settings-ai-key-remove = Remove
settings-ai-get-key = Get a key
settings-ai-model = Model
settings-ai-model-pick = Pick or type a model
settings-ai-model-name = Model name
settings-ai-refresh = Refresh
settings-ai-connect = Connect
settings-ai-need-key = Add the API key to see its models
settings-ai-vision = Send thumbnails too (needs a model that takes images)
# How many assets go in each request to the model.
settings-ai-batch = Per request
settings-ai-batch-unit = assets (fewer for small local models, more for big hosted ones)

## SettingsPage.vue: ChatGPT sign-in

settings-chatgpt-account = Account
settings-chatgpt-checking = Checking…
settings-chatgpt-status-as = Signed in as { $email }
settings-chatgpt-status = Signed in
settings-chatgpt-signed-in-as = Signed in to ChatGPT as { $email }
settings-chatgpt-signed-in = Signed in to ChatGPT
settings-chatgpt-signed-out = Signed out of ChatGPT
settings-chatgpt-continue = Continue with ChatGPT
settings-chatgpt-sign-out = Sign out
settings-chatgpt-sign-out-title = Sign out of ChatGPT?
settings-chatgpt-sign-out-in-use = AI tagging uses your ChatGPT plan, so it stops until you sign in again or pick another service.
settings-chatgpt-sign-out-body = Hoard forgets the sign-in and tells OpenAI to end it.
settings-chatgpt-manage = Manage usage
# The pieces of “Finish signing in in the window that opened (open it again). If it ends on a page that won’t load, at an address starting with http://127.0.0.1, copy that address and paste it here:” “open it again” is a link; the address is kept as it is.
settings-chatgpt-finish-before = Finish signing in in the window that opened (
settings-chatgpt-finish-link = open it again
settings-chatgpt-finish-middle = ). If it ends on a page that won’t load, at an address starting with{ " " }
settings-chatgpt-finish-after = , copy that address and paste it here:
settings-chatgpt-paste = The address the sign-in ended on
settings-chatgpt-finish = Finish
# “Manage usage” is the link beside it; “Settings → Security and login → Sign in with ChatGPT” is where to go on chatgpt.com.
settings-chatgpt-usage = Tagging requests count toward your ChatGPT plan’s usage. Manage usage shows what Hoard has used and lets you limit it. To disconnect Hoard from ChatGPT itself, go to Settings → Security and login → Sign in with ChatGPT on chatgpt.com.

## SettingsPage.vue: Local models

# The state of a model on the local model server.
settings-local-downloading-progress = Downloading { $percent }% · { $done } of { $total }
settings-local-downloading = Downloading…
settings-local-incomplete = Download stopped
settings-local-failed = Failed to start last time
settings-local-in-use-running = In use · running
settings-local-in-use = In use
settings-local-starting = Starting…
settings-local-running = Running
settings-local-ready-images = Ready · takes images
settings-local-ready-text = Ready · text only
settings-local-delete-title = Delete { $name }?
settings-local-delete-in-use = AI tagging uses this model, so it stops until you pick another. Its files are deleted from the model server.
settings-local-delete-downloading = The download stops and what came down so far is deleted.
settings-local-delete-body = Its files are deleted from the model server. You can download it again later.
settings-local-delete = Delete
settings-local-deleting = Deleting…
settings-local-cancel = Cancel
settings-local-resume = Resume
settings-local-download = Download
# The pieces of “Start it with docker compose up -d llm (or cargo xtask llm when developing), then try again. A server that runs just one model works too: give its model’s name below.” The commands are kept as they are; “try again” is a button.
settings-local-start-before = Start it with{ " " }
settings-local-start-or = { " " }(or{ " " }
settings-local-start-developing = { " " }when developing), then{ " " }
settings-local-start-retry = try again
settings-local-start-after = . A server that runs just one model works too: give its model’s name below.
settings-local-list = On the model server
settings-local-none = Nothing downloaded yet. Pick one below; it’s kept on the server, and you can switch any time.
settings-local-catalog = Models to download
# A model's download size in GB, and its license.
settings-local-size = { $size } GB · { $license }
settings-local-other = Another model from Hugging Face
# owner/name-GGUF:Q4_K_M is the form of a Hugging Face model name; keep it as it is.
settings-local-other-placeholder = Another from Hugging Face: owner/name-GGUF:Q4_K_M

## SettingsPage.vue: Adding packs

settings-store-pages = Store pages
settings-store-pages-what = New packs are looked up on the stores in the background, so they get their store page, seller and license.
settings-store-lookup = Look up store pages automatically
settings-unreal = Unreal packages
settings-unreal-reset = Unreal packages: back to the default
settings-unreal-what = What to do with .uasset files.
# A checkbox, off by default. .ddp files are Unreal Editor's cache of prepared data, which it can make again.
settings-keep-unreal-cache = Keep Unreal’s cache files (.ddp)
settings-conv = Conversion rules
settings-conv-what = Convert files Hoard keeps to one format, such as every OBJ and FBX to GLB, so the library is all alike. The converted file takes the original’s place, with its name, tags, collections and links. Files in watched folders are never changed.
# A checkbox that turns one conversion rule on or off.
settings-conv-rule-on = On
settings-conv-to = Convert to
# Heading over the file formats a rule converts.
settings-conv-from = From
settings-conv-remove = Remove
settings-conv-remove-label = Remove rule { $n }
settings-conv-taken = Another rule converts this format
settings-conv-upright = Turn models upright as they’re converted (Y up, facing +Z), the way the pack’s models are shown
# Under a rule converting to FLAC. A FLAC holds the same sound in about half the space, with the rest of the WAV kept in it, so the WAV can be made again byte for byte; only a WAV whose samples a FLAC can’t hold is left as it is.
settings-conv-flac-what = The sound stays exactly the same, in about half the space, and everything else in the WAV (loop points, cue markers, tags) is kept in the FLAC, so the WAV can be put back exactly as it was at any time. WAVs with floating-point or 32-bit samples stay WAV.
settings-conv-add = Add a rule
# Before a number of days: "Keep originals for [30] days".
settings-conv-keep = Keep originals for
settings-conv-keep-days =
    { $count ->
        [one] day
       *[other] days
    }
settings-conv-keep-what = Until then, a converted file’s page can put the original back. Textures aren’t copied into a converted model: it points at the image files beside it. A model’s .mtl or .bin files stay.
settings-conv-save = Save rules
settings-conv-revert = Undo changes
settings-conv-existing = Convert files already in the library
settings-conv-saved = Conversion rules saved. They apply to packs added from now on.
settings-conv-converting =
    { $count ->
        [one] Converting one file in the background
       *[other] Converting { $count } files in the background
    }
settings-conv-nothing = Nothing in the library needs converting.
settings-conv-ask-title =
    { $count ->
        [one] Convert one file already in the library?
       *[other] Convert { $count } files already in the library?
    }
settings-conv-ask-body =
    { $packs ->
        [one] It’s in one pack.
       *[other] They’re in { $packs } packs.
    } Each original is kept for { $days } days, and until then it can be put back from its page.
settings-conv-ask-busy =
    { $count ->
        [one] One is in a pack still being added; it’s converted once that’s done.
       *[other] { $count } are in packs still being added; they’re converted once that’s done.
    }
settings-conv-ask-list = Files that would be converted
settings-conv-ask-more = …and { $count } more
settings-conv-ask-skipped = Left as they are:
settings-conv-skip-watched =
    { $count ->
        [one] one file in a watched folder
       *[other] { $count } files in watched folders
    }
settings-conv-skip-unity =
    { $count ->
        [one] one file a Unity project knows by its name
       *[other] { $count } files a Unity project knows by their names
    }
settings-conv-skip-used =
    { $count ->
        [one] one file a scene or another file names
       *[other] { $count } files a scene or another file names
    }
settings-conv-skip-beside =
    { $count ->
        [one] one file whose converted copy is in its pack already
       *[other] { $count } files whose converted copies are in their packs already
    }
settings-conv-skip-blender =
    { $count ->
        [one] one file Blender hasn’t read yet (Settings → Tools)
       *[other] { $count } files Blender hasn’t read yet (Settings → Tools)
    }
settings-conv-ask-new = Save, only new packs
settings-conv-ask-save-convert =
    { $count ->
        [one] Save and convert it
       *[other] Save and convert { $count } files
    }
settings-conv-ask-convert =
    { $count ->
        [one] Convert it
       *[other] Convert { $count } files
    }
settings-unreal-off = Leave as is
settings-unreal-off-hint = Convert from a pack’s page when you want to.
settings-unreal-keep = Convert, keep originals
settings-unreal-keep-hint = Textures, sounds and materials come out in common formats; the .uasset stays too.
settings-unreal-replace = Convert, drop originals
settings-unreal-replace-hint = Saves space once the content is out. Meshes still wait for the Unreal worker.

## SettingsPage.vue: Downloads

settings-tn = Texture names
settings-tn-saved = Texture names saved
settings-tn-reset = Texture names: back to the default
settings-tn-what = A material’s maps go out named after it and what each map is for, however the files are named: Rock_Normal.png, not rock_moss_xeokah0_raw_8K_Normal.png. The files in the library aren’t touched, and a map that a model or MTL sent with it names keeps that name, so the model still finds it.
settings-tn-toggle = Name texture maps by their material
settings-tn-style = Style
settings-tn-style-group = Naming style
settings-tn-descriptive = Descriptive
settings-tn-short = Short
settings-tn-custom = Your own
settings-tn-pattern = Pattern
# The pieces of “{name} the material, {map} what the map is for, {size} its size when the set comes in more than one (added on the end if the pattern leaves it out).” The {name}, {map} and {size} placeholders come between them, kept as they are.
settings-tn-hint-name = { " " }the material,{ " " }
settings-tn-hint-map = { " " }what the map is for,{ " " }
settings-tn-hint-size = { " " }its size when the set comes in more than one (added on the end if the pattern leaves it out).
settings-tn-example = Example
settings-tn-suffixes = Suffixes for each kind of map
settings-tn-slots = In GLB downloads, a texture packed inside a model with no file of its own is named after the material and the slot it fills, and these slots have suffixes too:
settings-tn-endings = Endings of your own
settings-tn-endings-what = A texture that isn’t one of a material’s maps keeps its own name, unless it ends in one of these: _diff → _BC sends rock_diff.png as rock_BC.png. Leave the second empty to drop the ending.
# The ending to look for at the end of a texture’s name.
settings-tn-ending-from = Ending
settings-tn-ending-from-example = _diff
# What the ending is swapped for.
settings-tn-ending-to = Swap for
settings-tn-ending-to-example = _BC
settings-tn-ending-add = Add an ending
settings-tn-ending-remove = Remove
# $ending is the ending the row looks for, like “_diff”.
settings-tn-ending-remove-label = Remove { $ending }

## SettingsPage.vue: General and Connection

settings-name = Name
settings-name-what = What this server is called in the top bar, the browser tab and on the sign-in page, so with more than one hoard you can tell which is which.
settings-name-what-desktop = What this library is called in the top bar.
settings-address = Address
settings-address-what = The address people and apps use to reach Hoard, when it isn’t the one this browser is on: a reverse proxy’s, a tunnel’s or a tailnet name, like https://hoard.example.com. Links Hoard hands out (to Claude and other apps, in sign-in, on its certificate) use it.
settings-public-url = Public address
settings-public-url-placeholder = From the browser’s address (e.g. https://hoard.example.com)
settings-public-url-default = from the browser’s address

## ProfilerPanel.vue: the profiler at the top of Settings → Performance

profiler = Profiler
profiler-what = What Hoard has been doing over the last ten minutes, updated every two seconds while you watch. It’s kept in memory only and starts over when Hoard restarts.
profiler-starting = The first readings arrive in a moment.
profiler-failed = Couldn’t read the profiler: { $error }
profiler-cpu = Processor use
profiler-cpu-hoard = Hoard
profiler-cpu-machine = Whole machine
# Read out for the processor chart; $hoard and $machine are percentages like "12%".
profiler-cpu-summary = Hoard is using { $hoard } of the processors, and the whole machine { $machine }.
profiler-ram = RAM
profiler-ram-peak = Most
# The whole machine's RAM: $used and $total are sizes like "12.3 GB".
profiler-ram-of = { $used } of { $total }
# Read out for the RAM chart; $hoard and $peak are sizes like "489 MB".
profiler-ram-summary = Hoard is using { $hoard } of RAM, and used at most { $peak } in the last ten minutes.
profiler-serving = Requests in progress
profiler-working = Working on
profiler-working-none = Nothing ran in the background.
profiler-working-more =
    { $count ->
        [one] And one more.
       *[other] And { $count } more.
    }
profiler-requests = Time serving requests
profiler-requests-what = Each bar is ten seconds of requests, their time split by where it went.
# Where a request’s time goes. Each has a longer explanation shown on hover.
profiler-part-db = Database
profiler-part-db-title = Waiting for the database and running its queries
profiler-part-disk = Disk
profiler-part-disk-title = Reading stored files, and compressing what’s sent
profiler-part-send = Sending
profiler-part-send-title = Waiting while the network takes what was sent
profiler-part-other = Other
profiler-part-other-title = Working out the answer
profiler-request-count =
    { $count ->
        [one] { $count } request
       *[other] { $count } requests
    }
profiler-requests-none = No requests in the last ten minutes.
# The slowest request in a ten-second bar; $route is like "GET /api/assets/{id}", $time like "120 ms".
profiler-slowest = Slowest: { $route }, { $time }
profiler-routes = By route
profiler-route = Route
profiler-count = Requests
profiler-average = Average
profiler-p95 = Slowest 5%
profiler-split = Where the time went
profiler-sent = Sent
# Stands in for a route name: the web pages, scripts and pictures of Hoard’s own interface.
profiler-portal = the interface’s own files

## SettingsPage.vue: Performance

settings-render = 3D thumbnails
settings-render-toggle = Render thumbnails for 3D models
# $renderer is the graphics card or software renderer's name.
settings-gpu-on = On the GPU: { $renderer }
settings-gpu-software = No GPU found, so in software ({ $renderer })
settings-gpu-none = No GPU or software renderer found, so models get no thumbnails
settings-thumbs = Thumbnails
# Under Thumbnails in Settings → Performance, above the choices of size and quality.
settings-thumbs-what = Kept as WebP, compressed or exact, whichever is smaller. A small picture that's smaller as it is stays its own thumbnail. Changing these remakes the thumbnails you have, in the background.
# Shown in a chip after the text above. $size is a size like 1.2 GB, how much space previews take now.
settings-previews-size = Previews: { $size }
# The note after choosing: $quality is the choice.
settings-thumbs-saved = Thumbnails: { $quality }
# Above the choices of how many pixels across thumbnails are made.
settings-thumbs-size = Size
# A choice of size: $px is how many pixels across, 128 or 256.
settings-thumbs-size-option = { $px } px
# The quality each choice makes thumbnails at, before its hint: $quality is a number like 75.
settings-thumbs-quality = Quality { $quality }.
settings-thumbs-small = Smaller
settings-thumbs-small-hint = Fine in the grid; a little soft up close.
settings-thumbs-balanced = Balanced
settings-thumbs-balanced-hint = Hard to tell from the original at thumbnail size.
settings-thumbs-sharp = Sharper
settings-thumbs-sharp-hint = About twice the size of Balanced.
settings-motion-thumbs = Moving thumbnails for animations
settings-motion-thumbs-what = Each animation also gets a short looping movie of it playing, shown while you point at its tile. They take about 40 KB each and a while to make for a big library. Turning this off deletes them.
settings-motion-fps = Frame rate
settings-motion-fps-option = { $fps } fps
settings-motion-fps-what = Smoother movies take longer to make and more room: about twice as much at 24 fps as at 12, and more again at 30. Changing it makes them all again.
settings-limits = Work and limits
settings-limits-what = Each one saves when you leave the field or press Enter. Sizes take units: 100 GB, 512 MB, 1.5 TB; a plain number is GB.
settings-workers = Background workers
settings-workers-unit = jobs at once (ingest, tagging, conversions)
settings-unreal-workers = Unreal conversions
settings-unreal-workers-unit = at once, out of the workers (each takes far more memory and disk)
settings-workers-free-memory = More than one job
settings-workers-free-memory-off = Start as many as set above
settings-workers-free-memory-on = Start another only while memory is free
# After the percent box, when "Start another only while memory is free" is picked.
settings-workers-free-memory-unit = % of memory free, to start each job past the first
settings-workers-free-memory-what = Leaves room for other work on the same computer: with less memory free than this, Hoard waits for a job to finish before it starts another. One job always runs.
settings-max-upload = Largest upload
settings-max-upload-unit = per file
settings-max-expand = Largest pack
settings-max-expand-unit = once unpacked
settings-conversion-cache = Converted downloads
# After the size box; $size is how much is kept now, like 1.2 GB.
settings-conversion-cache-unit-now = kept at most, { $size } now; the least recently used go first
settings-conversion-cache-unit = kept at most; the least recently used go first
settings-cache-limit = Cache limit
# After the size box of the cache limit.
settings-cache-limit-unit = at most, Unreal Editor included
settings-cache-limit-what = The cache is everything Hoard keeps besides your library and its database: thumbnails and previews, imports being unpacked, conversions' scratch, and the programs and models it downloads, Unreal Editor included. At the limit, new work waits, and work under way stops and goes back in the queue. Work also stops when a disk Hoard writes to is nearly full.
settings-db-log-limit = Database log
settings-db-log-limit-unit = emptied once this big; 0 never
settings-db-log-limit-what = Hoard writes each change to a log beside the database first and moves it in later. While jobs and pages keep reading, the log can't start over, so it grows to gigabytes and every read slows down. Past this size Hoard empties it, holding back writes for a second at most.
# Under the cache limit. Every variable but $pct (a whole number) is a size such as "1.2 GB".
settings-cache-limit-now = { $used } used now ({ $pct }%): Unreal Editor { $unreal }, work under way { $work }, previews { $previews }, tools and models { $tools }
settings-cache-full = The cache is at its limit, so background work is waiting. Raise the limit, or make room.

## SettingsPage.vue: Maintenance

settings-updates = Updates
settings-version = This is Hoard { $version }.
settings-update-check = Check GitHub once a day for a new release
settings-desktop-updates = Hoard looks for a new release each time it starts, downloads it in the background, and installs it when you quit.
settings-backups = Scheduled backups
settings-backups-what = The database backs itself up on its own; each backup shows in the history below.
settings-backup-every = Back up
settings-backup-off = Never
settings-backup-daily = Every day
settings-backup-weekly = Every week
settings-backup-keep = Keep
settings-backup-keep-unit = newest scheduled backups
settings-backup-copy-to = Also copy to
settings-backup-copy-to-none = No other folder
settings-backups-kept = Each goes in the backups folder as hoard-auto-…db, and to the other folder (another disk, or one a sync app backs up) when there’s one, given by its full path on the server. Only older scheduled backups are removed; ones made by hand stay.

## AboutPanel.vue (Settings → About)

about-what = Hoard keeps game assets (models, textures, sounds, music, sprites and more) in one library you can search, preview and take from, shared with everyone you let in.
about-version = Version
about-edition = Edition
# Which build this is: the server (in a browser), the desktop app, or the desktop app bought on Steam.
about-edition-server = Server
about-edition-desktop = Desktop app
about-edition-steam = Desktop app from Steam
about-made-by = Made by
about-source = Source code on GitHub
about-issues = Report a problem
about-discord = Chat with us on Discord
about-steam = Hoard on Steam
about-license = License
about-license-what = Hoard is open source under the MIT No Attribution license: use it, change it and share it however you like.
about-downloaded = Downloaded when needed
about-downloaded-what = Hoard doesn’t come with these. It downloads each one the first time something needs it, and each comes under its own license.
about-blender = Converts 3D models and makes their thumbnails.
about-ffmpeg = Converts sound and video and makes their previews.
about-siglip = Finds pictures by what’s in them.
about-clap = Finds sounds by what they sound like.
about-models = Models you pick for the local AI server come under their makers’ licenses.
about-built-with = Built with
about-built-with-what = The open source libraries Hoard is made from, with their licenses.
about-steamworks = The Steam build also includes the Steamworks SDK, © Valve Corporation.
about-licenses-loading = Loading the list…
about-licenses-failed = The list couldn’t be loaded.
about-filter = Filter by name or license
# How many libraries the filter leaves, of all of them.
about-count = { $shown } of { $total }
about-no-license = No license given
about-report = Report a problem…

## Report a problem (ReportDialog.vue)

report-title = Report a problem
report-what = This is what an issue on GitHub needs for the problem to be looked into. Nothing private is in it: access tokens, passwords, keys, email addresses and your name in folder paths are taken out. Read it over before you send it.
report-loading = Gathering the report…
# $error is why, as the server said it.
report-failed = The report couldn’t be gathered: { $error }
report-log = What the server logged lately
report-copy = Copy
report-copied = Copied the report.
report-github = Open an issue on GitHub
report-github-hint = The new issue is filled in with this. When the log is too long for that, only its last lines go in; Copy has all of it.
report-close = Close

## Asset kinds (api.ts)

api-kind-texture = Textures
api-kind-vector = Vector art
api-kind-sheet = Sprite sheets
api-kind-audio = Audio
api-kind-model = Models
api-kind-animation = Animations
api-kind-font = Fonts
api-kind-shader = Shaders
api-kind-material = Materials
api-kind-video = Video
api-kind-document = Documents
api-kind-data = Data
api-kind-other = Other
# The same, as they read in the middle of a sentence, in the command palette’s “Only { $kind }”.
api-kind-texture-name = textures
api-kind-vector-name = vector art
api-kind-sheet-name = sprite sheets
api-kind-audio-name = audio
api-kind-model-name = models
api-kind-animation-name = animations
api-kind-font-name = fonts
api-kind-shader-name = shaders
api-kind-material-name = materials
api-kind-video-name = video
api-kind-document-name = documents
api-kind-data-name = data
api-kind-other-name = other

## What's new in Hoard (news.ts, NewsTray.vue, NewPip.vue)

# The top bar's button, e.g. "4 new".
news-button = { $count } new
news-button-title =
    { $count ->
        [one] { $count } new thing in Hoard
       *[other] { $count } new things in Hoard
    }
# The gold dot by something new, read out by screen readers; with a count on a Settings page's name.
news-pip =
    { $count ->
        [one] New in Hoard
       *[other] { $count } new things here
    }
news-title = New in Hoard
news-to-find =
    { $count ->
        [one] { $count } to find
       *[other] { $count } to find
    }
news-close = Close
news-got-it = Got it
news-take-me = Take me there
news-look-again = Look again
news-none = Nothing new to find right now.
news-seen-lately = Seen lately
news-stop-pointing = Stop pointing out new things
news-point-out = Point out new things again
news-mark-all = Mark all seen
news-marked-seen =
    { $count ->
        [one] { $count } thing marked seen
       *[other] { $count } things marked seen
    }
# The new things themselves: a short title and a sentence or two on what it is.
news-explorer-far-title = The mesh explorer sees farther
news-explorer-far-body = Models show as thumbnails up to 100 m away. True size lays the rows out so each model takes as many floor squares as it needs, and dragging to look holds the mouse, as a game does.
news-experiments-title = Try features early
news-experiments-body = Settings › Experimental lists features still being worked on, each off until you turn it on in your browser. First up: far copies in the mesh explorer.
news-pack-covers-title = Packs show their own pictures
news-pack-covers-body = A pack that comes with previews or screenshots uses them as its cover, stepping through them while the pointer is over it on the packs list, and on its panel.
news-models-read-title = More 3D formats, no Blender needed
news-models-read-body = Collada, X3D, VRML, OFF and VRM models, BVH animations and Gaussian splats now get thumbnails, facts and the 3D viewer without Blender, and download as GLB.
news-mesh-explorer-title = Fly among a search's models
news-mesh-explorer-body = The cube button above search results that hold 3D models opens the mesh explorer: every model the search found, laid out in rows on an endless floor to fly around.
news-tag-lookalikes-title = Merge tags that look alike
news-tag-lookalikes-body = Tags that seem to be the same one, such as a plural, words run together, a letter out or a bare word and its namespaced twin, are listed to merge or mark as different.
news-mcp-everything-title = AI apps can do what you can
news-mcp-everything-body = Claude and other AI apps connected over MCP can now do anything the Hoard web app does, with exactly the permissions of the account or token they sign in with.
news-themes-title = Ten light and ten dark themes
news-themes-body = Sky, Mint, Apricot and Lemon join the light themes and Midnight, Lagoon and Neon the dark, and the new look spreads out from the tile you pick.
news-tiles-move-title = Keep tiles moving
news-tiles-move-body = Animations and animated pictures on the library tiles can play all the time, not only under the pointer.
news-motion-trails-title = Motion trails on animations
news-motion-trails-body = An animation’s thumbnail traces the path its character takes, with a dot where it is right now.
news-tags-under-title = A tag finds everything under it
news-tags-under-body = Typing a tag in the search box finds everything under it too, a minus in front leaves all of that out, and an asset's panel shows the broader tags its own go under.
news-motion-fps-title = A frame rate for moving thumbnails
news-motion-fps-body = Animation thumbnails can now be made at 12, 24 or 30 frames a second.
news-text-size-title = Text size and spacing
news-text-size-body = Make the writing bigger or smaller and the page roomier or more compact, and pick what the tiles and the top bar show.
news-tag-tree-title = Tags inside tags
news-tag-tree-body = Put a tag under a broader one, so searching vehicle finds car and sedan too. Nest them on Settings → Tags or on a tag’s own page.
news-bulk-edit-title = Edit many at once
news-bulk-edit-body = Select some assets and press E to change their tags, license, rating and more together, with Undo.
news-backups-title = Scheduled backups
news-backups-body = Back the database up every day or every week, keep the newest few, and copy each one to another folder.

## Toasts, dialogs and loading (ui.ts, UiLayer.vue, lazy.ts)

# The button on a toast that takes back what was just done.
ui-undo = Undo
# When something happened, e.g. "synced today".
ui-today = today
ui-yesterday = yesterday
ui-days-ago =
    { $days ->
        [one] { $days } day ago
       *[other] { $days } days ago
    }
ui-notifications = Notifications
ui-dismiss = Dismiss
ui-cancel = Cancel
# While part of the app loads; $what names it, e.g. "the 3D viewer" or "settings".
ui-lazy-loading = Loading { $what }…
# When part of the app couldn't load; $what names it. Followed by a reload button.
ui-lazy-failed = Couldn't load { $what }.
ui-lazy-reload = Reload the page

## ResetButton.vue

# Tooltip on the button that puts a setting back; $value is the default.
reset-title = Reset to the default: { $value }
reset-label = Reset to the default, { $value }

## SizeInput.vue

size-invalid = A size like 100 GB, 512 MB or 1.5 TB
size-hint = A size like 100 GB, 512 MB or 1.5 TB; a plain number is GB

## AuthPanel.vue (Settings → Authentication)

auth-load-failed = Couldn't load the authentication settings: { $error }
auth-saved = Saved. It applies to the next sign-in.
# How people sign in: Hoard's own accounts.
auth-method-internal = Internal
auth-method-internal-hint = Names and passwords kept by Hoard, added in Settings → Account.
auth-method-ldap-hint = A directory checks the name and password typed on the sign-in page: OpenLDAP, FreeIPA, LLDAP, or another LDAP server.
auth-method-ad-hint = Windows domain accounts sign in with their usual name and password.
auth-method-oauth-hint = A “Sign in with…” button that goes to Google, Microsoft, GitHub, Keycloak, Authentik or another provider and back.
# Choices for "Sign people out".
auth-session-unused = After 30 days unused
auth-session-1h = 1 hour after signing in
auth-session-8h = 8 hours after signing in
auth-session-day = A day after signing in
auth-session-week = A week after signing in
auth-session-30d = 30 days after signing in
auth-session-hours =
    { $hours ->
        [one] { $hours } hour after signing in
       *[other] { $hours } hours after signing in
    }
# Roles, as labels.
auth-role-view = Can look
auth-role-edit = Can change
auth-role-admin = Admin
# Roles as words in a sentence: "They’d be: can change."
auth-role-word-view = can look
auth-role-word-edit = can change
auth-role-word-admin = admin
# $role is one of the role words above.
auth-role-word-default = { $role } (the default role)
auth-tls-starttls-hint = Plain LDAP (port 389) switched to TLS before anything is sent.
auth-tls-ldaps-hint = TLS from the start (port 636).
# No connection security.
auth-tls-none = None
auth-tls-none-hint = Passwords cross the network as they are. Only on a network you trust.
auth-test-failed = Couldn't test: { $error }
auth-preset-custom = Other (OpenID Connect)
auth-preset-custom-note = Keycloak, Authentik, Authelia, Okta, Zitadel and others: give the issuer and Discover fills in the addresses.
auth-preset-google-note = Make an OAuth client (Web application) in Google Cloud Console → APIs & Services → Credentials. Google sends no groups, so give roles in Settings → Account, and turn off making accounts at first sign-in unless anyone with a Google account should get in.
auth-preset-microsoft-note = Register an app in Entra ID → App registrations (a Web redirect to the address below). Put your tenant ID in place of “organizations” to let only your organization in. For roles from groups, add the groups claim under Token configuration: it lists group IDs.
auth-preset-github-note = Make an OAuth app in GitHub → Settings → Developer settings. GitHub sends no groups, so give roles in Settings → Account, and turn off making accounts at first sign-in unless anyone with a GitHub account should get in.
auth-preset-gitlab-note = Make an application in GitLab → Preferences → Applications (or your instance’s admin area: change gitlab.com in the addresses).
auth-discovered = Filled in the provider’s addresses.
auth-copied = Copied
auth-copy-failed = Couldn’t copy: select it and copy it yourself
# A heading, the label of the choice of sign-in methods, and the text before the OAuth button's name.
auth-sign-in-with = Sign in with
auth-own-accounts-still-work = Hoard’s own accounts still sign in with their own passwords, so a directory or provider that’s down or set up wrong can’t lock you out.
auth-sessions = Sessions
auth-sign-out-after = Sign people out
auth-ldap-server = LDAP server
auth-server-type = Server type
auth-server-type-custom = Custom
auth-servers = Servers
auth-server-n = Server { $n }
auth-remove-server-n = Remove server { $n }
auth-remove = Remove
auth-add-server = Add a server
auth-servers-hint = The next is tried when one can’t be reached.
auth-security = Security
auth-connection-security = Connection security
auth-skip-verify = Don’t check the server’s certificate (only to try things out)
auth-ca = Certificate authority
auth-ca-placeholder = -----BEGIN CERTIFICATE-----  (empty: the ones the system trusts)
auth-lookup = Looking people up
auth-anonymously = Anonymously
# The directory account Hoard looks people up with.
auth-reader-account = Reader account
auth-reader-password = Its password
auth-saved-type-to-replace = Saved: type to replace
auth-people-under = People are under
auth-name-attribute = Name attribute
auth-only-matching = Only entries matching
auth-groups-under = Groups are under
auth-groups-under-placeholder = ou=groups,dc=example,dc=com  (empty: only memberOf)
auth-their-groups = Their groups
# {dn} and {user} are placeholders typed into the group filter: keep them as they are.
auth-group-filter-hint = { "{" }dn{ "}" } is the person’s entry, { "{" }user{ "}" } the name they signed in with.
auth-test = Test
auth-test-hint = Reaches each server and signs in as the reader account. With a name and password, signs in as them too and shows what Hoard would make of it. Nothing is saved.
auth-test-user = Someone to sign in as
auth-test-user-placeholder = Someone to sign in as (optional)
auth-test-password = Their password
auth-testing = Testing…
auth-test-connectivity = Test connectivity
# After a server's address in the test results.
auth-test-server-ok = reached, and the reader account signed in
# "<name> signed in (<dn>)." in three parts around the person's name and their directory entry.
auth-test-signed-in-before = { "" }
auth-test-signed-in-middle = { " " }signed in (
auth-test-signed-in-after = ).
# $role is a role word ("can change") or "<role> (the default role)".
auth-test-role = They’d be: { $role }.
auth-test-no-role = They’re in none of the groups listed under Roles, so they’d be turned away.
auth-test-groups = Groups: { $groups }
auth-test-no-groups = No groups found.
auth-provider = Provider
auth-redirect = Redirect address
auth-copy = Copy
auth-redirect-hint = Give the provider this when you make Hoard’s client. It comes from the public address in Settings → Connection, or the address you’re using.
auth-issuer = Issuer
auth-discover = Discover
auth-client-id = Client ID
auth-client-secret = Client secret
auth-authorization-url = Authorization address
auth-token-url = Token address
auth-userinfo-url = User info address
auth-userinfo-placeholder = (empty: the ID token says who it is)
auth-scopes = Scopes
# The claim a person's name is read from.
auth-name-from = Name from
auth-groups-from = Groups from
auth-groups-from-placeholder = (none)
# The text on the "Sign in with…" button.
auth-button = Button
# Shown after "Sign in with" when the button has no name of its own.
auth-button-placeholder = your account
auth-accounts = Accounts
auth-provision = Make a Hoard account the first time someone signs in
auth-provision-on-hint = Otherwise an admin adds each person first, in Settings → Account.
auth-provision-off-hint = An admin adds each person first, in Settings → Account, choosing how they sign in.
# $provider is Google, GitHub and the like.
auth-open-to-anyone = Anyone with a { $provider } account can get in. Add viewer groups below, or turn this off and add people yourself.
auth-new-accounts = New accounts
auth-roles-from-groups = Roles from groups
auth-roles-hint = Groups whose members get each role, one per line, by name or DN. The highest that matches wins, and it’s checked at each sign-in. With none listed, new accounts get the role above and an admin changes it after. With groups listed under Can look, only members of a listed group may sign in.
auth-roles-hint-oauth = Groups whose members get each role, one per line, by name or DN (or whatever the groups claim lists). The highest that matches wins, and it’s checked at each sign-in. With none listed, new accounts get the role above and an admin changes it after. With groups listed under Can look, only members of a listed group may sign in.
auth-saving = Saving…
auth-save = Save

## HttpsPanel.vue (Settings → Connection)

https-load-failed = Couldn't load HTTPS: { $error }
https-off-redirecting = HTTPS is off. Taking you to http://
https-now-on = HTTPS is on
https-saved = Saved. New connections use the new certificate.
https-now-off = HTTPS is off
https-http3-failed-toast = HTTP/3 couldn't start: { $error }
https-copied = Copied
https-copy-failed = Couldn’t copy: select it and copy it yourself
https-mode-off = Off
https-mode-off-hint = Hoard serves HTTP. A proxy or tunnel can provide HTTPS.
https-mode-own = Hoard’s own certificate
https-mode-own-hint = Hoard makes one for this server’s addresses. Install Hoard’s certificate authority once on each device and its browsers trust it.
https-mode-custom = My certificate
https-mode-custom-hint = One you already have, e.g. from tailscale cert or Let’s Encrypt. Browsers trust it without installing anything.
# $host is the address in the browser's bar.
https-untrusted-own = This browser doesn’t trust it for { $host } yet: install Hoard’s certificate authority below. You’ll see a warning you can click past.
https-untrusted-uncovered = This browser doesn’t trust it for { $host } yet: the certificate doesn’t cover this address. You’ll see a warning you can click past.
https-untrusted = This browser doesn’t trust it for { $host } yet. You’ll see a warning you can click past.
# The heading over how HTTPS is right now.
https-now = Now
https-start-failed = HTTPS is set up but couldn’t start: { $error }
https-on-port = HTTPS is on, on port { $port } like http://.
https-using-it = This browser is connected over HTTPS.
# $url is this page's https:// address.
https-open = Open { $url }
https-trusted = This browser trusts it.
# "Certificate for <names>, until <date>." in two parts around the names it covers.
https-cert-for-before = Certificate for{ " " }
https-cert-for-after = , until { $date }.
https-cert-for-after-own = , until { $date } (renewed by itself).
# "It doesn’t cover <address>, the address you’re using." in two parts around the address.
https-not-covered-before = It doesn’t cover{ " " }
https-not-covered-after = , the address you’re using.
https-is-off = Hoard’s own HTTPS is off.
https-addresses = Addresses
https-addresses-hint = The certificate covers the addresses Hoard found, and any you add (a name your router gives it, a Tailscale name).
# $name is an address on the certificate.
https-remove-name = Remove { $name }
https-another-address = Another address
https-another-address-placeholder = Another address, e.g. nas.local
https-add = Add
https-your-cert = Your certificate
# "Saved: <names> from <issuer>, until <date>. …" in two parts around the names the saved certificate covers.
https-saved-cert-before = Saved:{ " " }
https-saved-cert-after = { " " }from { $issuer }, until { $date }. Paste a new one to replace it.
# Around "-----BEGIN", which stays as it is.
https-pem-before = The certificate (with its chain) and its private key, as PEM text: the files that start with{ " " }
https-pem-after = .
https-certificate = Certificate
https-choose-file = Choose file…
https-private-key = Private key
# "For <names>, from <issuer>, until <date> (<days> days)." in two parts around the names a pasted certificate covers.
https-checked-before = For{ " " }
https-checked-after = , from { $issuer }, until { $date }.
https-checked-after-days =
    , from { $issuer }, until { $date } ({ $days ->
        [one] { $days } day
       *[other] { $days } days
    }).
https-self-signed = It’s self-signed: browsers will warn about it.
https-key-matches = The key matches.
https-where-to-get = Where to get one
# After "Tailscale:", around the command "tailscale cert <name>.<tailnet>.ts.net".
https-get-tailscale-before = turn on HTTPS for your tailnet, then run{ " " }
https-get-tailscale-after = { " " }on the server and upload the two files. They last 90 days: run it again and upload them again before then.
https-get-acme-title = Let’s Encrypt or another ACME client
# After the title above, around the file names fullchain.pem and privkey.pem.
https-get-acme-before = (certbot, acme.sh, lego) for a domain you own: upload{ " " }
https-get-acme-and = { " " }and{ " " }
https-get-acme-after = .
https-get-proxy-title = A reverse proxy
https-get-proxy = (Caddy, Traefik, nginx, Cloudflare Tunnel) that has the certificate: leave HTTPS off here and let the proxy send plain http:// to Hoard.
https-trying = Trying it…
https-apply = Apply
https-apply-hint = Hoard tries the new setup first, and keeps what it has if that doesn’t work.
https-trust-title = Trust Hoard on your devices
https-download-ca = Download hoard-ca.crt
https-trust-hint = Install Hoard’s certificate authority once on each device, and its browsers trust this server (and any certificate Hoard makes for it later). It can only vouch for this Hoard. Fingerprint (SHA-256):
https-ca-windows = Open the file → Install Certificate → Current User → Place all certificates in the following store → Browse → Trusted Root Certification Authorities → Finish. Restart the browser.
# $subject is the name of Hoard's certificate authority.
https-ca-macos = Open the file; it goes into Keychain Access. Double-click “{ $subject }” there → Trust → When using this certificate: Always Trust.
https-ca-ios-title = iPhone and iPad
https-ca-ios = Download it in Safari and allow it. Settings → Profile Downloaded → Install. Then Settings → General → About → Certificate Trust Settings → turn on “{ $subject }”.
https-ca-android = Settings → Security → More security settings → Encryption & credentials → Install a certificate → CA certificate, and pick the file. (The names vary a little between phones; search Settings for “certificate”.)
# Linux steps, in three parts around two commands.
https-ca-linux-1 = Debian and Ubuntu:{ " " }
https-ca-linux-2 = . Fedora and Arch:{ " " }
https-ca-linux-3 = . Chrome on Linux keeps its own list: Settings → Privacy and security → Security → Manage certificates → Import.
https-ca-firefox = Firefox keeps its own list: Settings → Privacy & Security → Certificates → View Certificates → Authorities → Import, and tick “Trust this CA to identify websites”.
https-ca-cli-title = The hoard command line tool
# Around a hoard command and the variable name HOARD_CA_CERT.
https-ca-cli-before = { "" }
https-ca-cli-middle = , or put the path in{ " " }
https-ca-cli-after = .
https-options = Options
https-redirect = Send browsers on other devices from http:// to https://
https-redirect-hint = Only page loads are sent over. The hoard command line tool, the Unreal worker, scripts and AI apps keep working on http://, and so does http://localhost on the server itself.
# Before a Docker port mapping like "8080:8080/udp"; $port is the port number.
https-http3-hint-before = Faster on flaky Wi-Fi and phones. Needs HTTPS, and UDP port { $port } open as well as TCP (in Docker:{ " " }
https-http3-hint-after = ).
https-http3-running = Running.
https-http3-waits = It starts when HTTPS is on.
https-http3-failed = HTTP/3 couldn’t start: { $error }
https-lockout-title = If you get locked out
# In five parts around four addresses and commands, which stay as they are.
https-lockout-1 = { "" }
https-lockout-2 = { " " }on the server itself always works over plain http://. Or turn HTTPS off from the server’s command line and start Hoard again:{ " " }
https-lockout-3 = { " " }(in Docker:{ " " }
https-lockout-4 = , then{ " " }
https-lockout-5 = ).

## AccountPanel.vue (Settings → Account)

account-role-view = Can look
account-role-view-hint = Search, preview and download
account-role-edit = Can change
account-role-edit-hint = Also add, change, tag, collect and archive
account-role-admin = Admin
account-role-admin-hint = Also Settings, accounts and maintenance, and deleting for good
# How a new account signs in.
account-source-internal = A Hoard password
# $directory is the directory's kind, e.g. "LDAP" or "Active Directory".
account-source-ldap = Their { $directory } password
# $provider is the OAuth provider's name, e.g. "Google".
account-source-oauth = Signing in with { $provider }
# Beside an account that signs in through LDAP or Active Directory.
account-source-word-directory = directory
account-load-failed = Couldn't load accounts: { $error }
# $what says what failed (one of the messages below), $error why.
account-failed = { $what }: { $error }
account-password-failed = Couldn't change your password
account-password-changed = Password changed. Your other devices are signed out.
account-add-failed = Couldn't add { $name }
account-added = { $name } can sign in now.
account-role-failed = Couldn't change what { $name } can do
account-remove-title = Remove { $name }?
account-remove-body = They’re signed out everywhere and can’t sign in again. Nothing they added to the library is removed.
account-remove = Remove
account-remove-failed = Couldn't remove { $name }
account-token-failed = Couldn't make the token
account-copied = Copied
account-copy-token-failed = Couldn’t copy: select the token and copy it yourself
account-copy-failed = Couldn’t copy: select it and copy it yourself
# $name is what the token was made for.
account-revoke-title = Revoke “{ $name }”?
account-revoke-body = Anything still using it is turned away from now on.
account-revoke = Revoke
account-revoke-failed = Couldn't revoke “{ $name }”
# $app is a connected AI app, e.g. "Claude".
account-disconnect-title = Disconnect { $app }?
account-disconnect-body = It’s turned away from now on, and has to be connected again to use Hoard.
account-disconnect = Disconnect
account-disconnect-failed = Couldn't disconnect { $app }
account-guest-failed = Couldn't change that
# When a token or app hasn't been used.
account-never = never
account-you = You
account-sign-out = Sign out
# "Signed in as <name>, who is an admin." in two parts around the name.
account-signed-in-as-before = Signed in as{ " " }
account-signed-in-as-admin = , who is an admin.
account-signed-in-as-edit = , who can change the library.
account-signed-in-as-view = , who can look but not change anything.
account-app-signin = The Hoard app signs you in by itself, so there’s no password. Make an access token below for the engine plugins and the hoard command.
account-password-at-provider = Your password is kept by the provider you sign in with, so you change it there.
account-password-at-directory = Your password is kept by the directory you sign in with, so you change it there.
account-current-password = Current password
account-new-password = New password
account-new-password-again = New password again
account-change-password = Change password
account-password-mismatch = The new passwords don’t match.
account-password-rule = At least 8 characters.
account-people = People
account-people-hint = Each person can look (search, preview and download), change the library too (add, edit, tag, collect and archive), or be an admin as well (Settings, accounts and maintenance, and deleting for good).
# After your own name in the list of accounts.
account-you-tag = (you)
account-signs-in-oauth = Signs in with the OAuth provider
account-signs-in-directory = Signs in with the directory
# $date is when the account was made.
account-since = since { $date }
account-what-can-do = What { $name } can do
account-name = Name
account-how-sign-in = How they sign in
account-password-label = Password (at least 8 characters)
account-password-placeholder = Password (8+ characters)
account-what-they-can-do = What they can do
account-add = Add
account-ai-apps = Claude and other AI apps
account-ai-apps-hint = Add this address to Claude or any MCP app. The first time, you allow it here in the browser; then it can search, fetch, describe and tag assets as you.
# A fold that opens to the steps for Claude Code, claude.ai, Claude Desktop and Cowork.
account-claude-setup = How to add it to Claude
account-mcp-address = Hoard's MCP address
account-copy = Copy
# After "Claude Code:", in four parts around a command, a Copy button, "/mcp" and "/mcp__hoard__tag_pack".
account-claude-code-1 = run{ " " }
account-claude-code-2 = , then{ " " }
account-claude-code-3 = { " " }to sign in.{ " " }
account-claude-code-4 = { " " }describes a pack.
# After "claude.ai, Claude Desktop and Cowork:".
account-claude-ai = Settings → Connectors → Add custom connector, paste the address, then Connect. These connect from Anthropic’s servers, so Hoard has to be reachable from the internet over HTTPS.
account-claude-ai-local = Settings → Connectors → Add custom connector, paste the address, then Connect. These connect from Anthropic’s servers, so Hoard has to be reachable from the internet over HTTPS (this address isn’t: set the Public address in Settings → Connection).
# $user is who connected the app; $since and $used are dates, or "never".
account-connection-meta = for { $user } since { $since } · last used { $used }
account-no-apps = No apps connected yet.
account-live = Using Hoard now
account-live-hint = Apps that have asked Hoard for something in the last 10 minutes. This keeps itself up to date.
# $what is the name of what the app asked for (like search_assets), as it is; $when is like "12 seconds ago".
account-live-last = last: { $what } · { $when } · requests: { $calls }
account-tokens = Access tokens
account-tokens-intro = For what can’t sign in through the browser: scripts, the command line, MCP clients and the Unreal worker. Each can do what you choose, up to what you can, but never manage accounts or tokens.
# The second of the two ways to make a token, beside the quick link: one that lasts until it's revoked.
account-lasting = Long-lived token
account-lasting-intro = For the command line, scripts and the Unreal worker. Shown once, then it works until you revoke it.
# Followed by "Authorization: Bearer <token>", which stays as it is.
account-bearer = MCP clients and other programs send it in a header:
account-tokens-admin = You see everyone’s tokens and connected apps; others see their own.
# "<name>: copy it now. …" around the new token's name.
account-made-before = { "" }
account-made-after = : copy it now. It isn’t shown again.
account-new-token = The new token
# In three parts around a hoard command and HOARD_TOKEN.
account-cli-1 = For the CLI:{ " " }
account-cli-2 = , or put it in{ " " }
account-cli-3 = .
account-done = Done
# After a token's role; $made and $used are dates (or "never"), $by who made it.
account-token-meta = made { $made } · last used { $used }
account-token-meta-by = made { $made } by { $by } · last used { $used }
account-no-tokens = No tokens yet.
account-token-name = What will use it
account-token-name-placeholder = What will use it, e.g. “Unreal worker”
account-token-role = What it can do
account-make-token = Make a token
account-guests = Guests
account-guests-allow = Let anyone who can reach the server browse without signing in
account-guests-hint = They can search, preview and download, but not add, change or delete anything, or see Settings.

## SignIn.vue

signin-create-title = Create your account
signin-title = Sign in
signin-setup-lede = This server doesn’t have an account yet. The one you make here can do everything; add accounts for other people from Settings → Account later.
# Over the library, when a guest tries to change something.
signin-overlay-lede = Browsing is open to everyone here, but changes need an account.
# $provider is the name on the button, set in Settings → Authentication (e.g. "Google").
signin-with = Sign in with { $provider }
signin-or-password = or with a name and password
signin-username = Username
signin-name = Name
signin-new-password = New password
signin-password = Password
signin-password-rule = At least 8 characters.
signin-confirm-password = Confirm password
signin-mismatch = The two passwords don’t match.
signin-setup-code = Setup code
# Around HOARD_SETUP_CODE, which stays as it is.
signin-setup-code-hint-before = The code this server was given in{ " " }
signin-setup-code-hint-after = .
signin-creating = Creating…
signin-signing-in = Signing in…
signin-create = Create account
signin-submit = Sign in
signin-keep-browsing = Keep browsing
# $directory is the directory's kind, e.g. "LDAP" or "Active Directory".
signin-directory-hint = Use your { $directory } name and password.
# In three parts around two commands, which stay as they are.
signin-forgot-1 = Forgot a Hoard password? On the server, run{ " " }
signin-forgot-2 = { " " }(in Docker,{ " " }
signin-forgot-3 = ) for a new one.

## SetupWizard.vue (first visit to a new server)

setup-title = Where should your library live?
setup-lede = Pick a folder on the server for Hoard to keep your packs in, or point it at a folder of packs you already have. You can add more locations, on other disks, from Settings later.
setup-lede-desktop = Pick a folder for Hoard to keep your packs in, or point it at a folder of packs you already have. You can add more locations, on other disks, from Settings later.
setup-unreachable = Couldn't reach the server: { $error }
setup-unreachable-desktop = Hoard isn't answering: { $error }
setup-try-again = Try again
setup-loading = Loading…
setup-start = Start the library
setup-ready = Your library is ready
# Around the library's folder, which stays as it is.
setup-managed-before = New packs go into{ " " }
setup-managed-after = . Drop files, folders or archives anywhere on the page to add your first ones.
setup-watched-before = Hoard is watching{ " " }
setup-watched-after = ; packs show up as it finds them. To upload as well, add a library Hoard keeps from Settings → Library locations.
setup-open = Open the library

## ConnectApp.vue (an app such as Claude asks to sign in)

# $app is the app's name, e.g. "Claude".
connect-title = Connect { $app }?
# "<app> will be able to …, acting as <name>. It can’t …" in two parts around the app's name and the account's name.
connect-lede-1 = { " " }will be able to search, download, describe and tag everything in this Hoard, acting as{ " " }
connect-lede-2 = . It can’t manage accounts or access tokens.
# Around the app's address, which stays as it is.
connect-back-before = You’ll go back to{ " " }
connect-back-after = . Disconnect it any time in Settings → Account.
connect-allow = Allow
connect-cancel = Cancel
connect-failed = Can’t connect this app
connect-go-library = Go to the library
connect-checking = Checking…

## InsecureNotice.vue (the line shown over plain http://)

insecure-text = This is plain http://, so a few things need HTTPS: 3D with WebGPU, the modern clipboard, installing Hoard as an app, and Claude connectors.
insecure-switch = Switch to https://
insecure-set-up = Set up HTTPS
insecure-dismiss = Don’t show this again

## FormatWizard.vue (Settings → Store files → teaching Hoard a store's file)

formatwizard-too-big = This file is too big to be read as a store’s.
formatwizard-not-json = This file isn’t valid JSON, so it’s shown as text.
formatwizard-read-failed = Couldn’t read the file: { $error }
formatwizard-back-title = Go back to the form?
formatwizard-back-body = Changes made in the TOML are lost: the form writes the format again from what it has.
formatwizard-back-to-form = Back to the form
# Why the format doesn't read the example file. $file is the file's name.
formatwizard-miss-name = Its files don’t take the name { $file }. Add it to Files.
formatwizard-miss-not-the-stores = What it recognizes the store’s files by isn’t in this file. Change Recognize by.
formatwizard-miss-no-title = It finds no title in this file. Pick the title.
# The same, short, beside a library file it tried.
formatwizard-miss-short-name = not its name
formatwizard-miss-short-not-the-stores = not the store’s
formatwizard-miss-short-no-title = no title
# $file is the format's file name; $packs how many packs are read again.
formatwizard-saved-packs =
    Saved { $file }. { $packs ->
        [one] { $packs } pack is
       *[other] { $packs } packs are
    } being read again.
formatwizard-saved = Saved { $file }.
formatwizard-save-failed = Couldn’t save the format: { $error }
formatwizard-zip-failed = Couldn’t make the zip: { $error }
formatwizard-stop-title = Stop teaching this file?
formatwizard-stop-body = The format isn’t saved.
formatwizard-stop = Stop
formatwizard-label = Format wizard
# $name is a format's name, e.g. "Kenney".
formatwizard-changing = Changing { $name }
formatwizard-starting-from = Starting from { $name }
formatwizard-title = Teach Hoard a store’s file
# "<file> in <pack>" in three parts around the file's path and the pack's name.
formatwizard-place-1 = { "" }
formatwizard-place-2 = { " " }in{ " " }
formatwizard-place-3 = { "" }
formatwizard-edit-toml = Edit as TOML
formatwizard-file-reference = The file, for reference.
# $field is a field's name in lower case, e.g. "title".
formatwizard-click-json = Click the { $field } in the file.
formatwizard-click-text = Click the { $field } in the file, or select it.
formatwizard-pick-first = Pick a field on the right, then click its value here.
formatwizard-loading = Loading…
formatwizard-the-format = The format
# Around docs/store-formats.md, which stays as it is.
formatwizard-syntax-before = The syntax is in{ " " }
formatwizard-syntax-after = .
formatwizard-store = Store
formatwizard-store-placeholder = The store’s name, like Kenney
formatwizard-files = Files
formatwizard-recognize = Recognize by
formatwizard-recognize-json = A key only the store’s files have
formatwizard-recognize-text = A line only the store’s files have
formatwizard-recognize-hint = One way a line; any of them will do. Needed when other files have the same name.
formatwizard-seller = Seller
formatwizard-seller-placeholder = When the file doesn’t say
formatwizard-tags = Tags
formatwizard-tags-placeholder = For everything it describes, comma-separated
formatwizard-fields = Fields
# $field is a field's name, e.g. "Title".
formatwizard-selector = { $field } selector
formatwizard-clear = Clear { $field }
formatwizard-pick = Pick
formatwizard-what-it-reads = What it reads
formatwizard-read-title = Title
formatwizard-read-seller = Seller
formatwizard-read-license = License
formatwizard-read-url = Store page
formatwizard-read-kind = Kind
formatwizard-read-tags = Tags
formatwizard-read-origin = Made in
formatwizard-read-size = Size
# $format is another format's name.
formatwizard-also = { $format } reads this file too. This format would be tried first.
formatwizard-library =
    { $files ->
        [one] { $files } file
       *[other] { $files } files
    } in { $packs ->
        [one] { $packs } pack
       *[other] { $packs } packs
    } have a name it takes. Of { $tried } tried, it reads { $read }.
formatwizard-library-none = No file in the library has a name it takes.
formatwizard-share = Share it
formatwizard-share-hint = A zip of the format, this file as its sample and what the sample reads as, laid out like Hoard’s repository, to send in so everyone gets it. Take out anything in the sample that shouldn’t be shared first.
formatwizard-sample = Sample to share
# $file is the zip's name.
formatwizard-download = Download { $file }
formatwizard-close = Close
formatwizard-use = Use it here
formatwizard-cancel = Cancel
settings-unreal-editor-what = { unreal-epic }
settings-unreal-download = Downloads the precompiled Linux x86-64 editor into Hoard’s tools folder. Allow tens of GB for the archive and installation.
settings-unreal-github-step-link-go = How to link them
settings-unreal-github-step-token = Make a GitHub token (classic) with only read:packages ticked.
settings-unreal-github-step-token-go = Make a token
settings-unreal-github-user = GitHub user name
settings-unreal-github-token = Token
settings-unreal-github-token-kept = Saved (type a new one to replace it)
settings-unreal-github-save = Save sign-in
settings-unreal-github-forget = Disconnect
settings-unreal-github-saved = GitHub sign-in saved; trying the download again
settings-unreal-github-forgotten = GitHub disconnected
settings-unreal-github-from-server = This server was also given a sign-in of its own (GHCR_TOKEN_FILE or DOCKER_CONFIG); it’s used when none is saved here.
settings-unreal-github-connect = Connect GitHub…
settings-unreal-github-connect-title = Connect GitHub
settings-unreal-github-connect-why = Epic shares Unreal Editor with GitHub accounts linked to Epic Games. Hoard asks only to read packages.
settings-unreal-github-sign-in = Sign in with GitHub
settings-unreal-github-enter-code = After clicking, GitHub opens in a new tab. Enter this code there.
settings-unreal-github-waiting = Waiting for GitHub…
settings-unreal-github-expired = That code has run out.
settings-unreal-github-denied = The sign-in was canceled at GitHub.
settings-unreal-github-failed = Couldn’t get a code from GitHub.
settings-unreal-github-again = Get a new code
settings-unreal-github-before = Before you start
settings-unreal-github-before-what = Link GitHub to your Epic Games account and accept the EpicGames invitation GitHub emails you.
settings-unreal-github-use-token = Use a token instead
settings-unreal-github-use-sign-in = Sign in with GitHub instead
settings-unreal-github-no-password = No password reaches Hoard
# Shown once GitHub is connected; $user is the GitHub user name.
settings-unreal-github-connected = Connected as { $user }; trying the download again
# $user is the GitHub user name Unreal Editor is downloaded as.
settings-unreal-github-as = Connected as { $user }
settings-unreal-github-as-what = Unreal Editor is downloaded as this GitHub account.
settings-unreal-github-none = GitHub isn’t connected
settings-unreal-github-none-what = Needed to download the editor.
settings-unreal-github-change = Change…
settings-unreal-image = Unreal version or image
settings-unreal-project = Unreal project (optional)
settings-unreal-project-what = If your editor was compiled for one project, give that project’s name or .uproject file. Exports then use its plugin choices. The project itself isn’t opened or changed.
settings-editor-path = Enter the executable path of your installed { $tool }. Automatic installation is available only in Docker.
error-unreal-image = Enter an Unreal 5 version, an Epic dev/dev-slim version tag, or an Epic SHA-256 image reference.
error-github-no-app = This server has no GitHub app to sign in through; use a token instead.
error-github-unreachable = Can’t reach GitHub.
# $reason is GitHub's own explanation, in English.
error-github-refused = GitHub turned the sign-in down: { $reason }

## Fab account sync

fab-title = Fab
fab-what = { store-wizard-help }
fab-login = Sign in with Epic
fab-paste = { fab-code-invalid }
fab-sync = { store-wizard-open }
fab-pause = { upload-cancel }
fab-counts = Queued: { $imported } · Unchanged/skipped: { $skipped } · Failed: { $failed }
fab-code-invalid = Paste the authorizationCode or the JSON from Epic’s sign-in page.
fab-signin-failed = Epic sign-in failed. Open the sign-in page again for a fresh code.
fab-sync-failed = { store-wizard-failed }
news-explorer-navigation-title = { explorer-title }
news-explorer-navigation-body = Left + right drag to pan · In true size, larger models load from farther away.

## Store account and catalog imports

stores-itch = Import owned itch.io asset packs using your API key. Games and tools are skipped.
stores-catalog = { store-wizard-help }
stores-blenderkit = Import your bookmarked models and HDRIs using your BlenderKit API key. Paid assets require access on your account; scenes and procedural materials are skipped.
stores-start = { settings-ai-connect }
stores-invalid = Check the API key and import options.
stores-connect-failed = Could not connect. Check your API key and network connection.
stores-sync-failed = { store-wizard-failed }
server-issues-server = Server errors
server-issues-server-blurb = Unexpected server failures and operational warnings. Include these details when reporting a bug.
store-wizard-open = Choose items
store-wizard-new = Select new
store-wizard-known = Previously imported
store-wizard-fresh = New
store-wizard-review = Review import
store-wizard-import = Import selected
store-wizard-back = Back
store-wizard-more = Show more
store-wizard-help = Choose items for a one-time import. New items are selected by default. Hoard remembers prior imports even after deletion or signing out. Nothing syncs automatically.
store-wizard-force = Reimport the selected previous imports: replace all their existing assets and asset edits, and restore deleted files.
store-phase-catalog = Reading the library…
store-phase-download = Downloading…
store-phase-inspect = Checking portable assets…
store-phase-extract = Unpacking…
store-wizard-failed = Import could not finish. Check the connection or sign in again.
news-store-import-title = More stores in Hoard
news-store-import-body = Import Fab and itch.io purchases, Poly Haven and ambientCG catalogs, and BlenderKit bookmarks from Settings → Adding. { store-wizard-help }
store-wizard-progress = { $bytes } · { $seconds } · { upload-files-of }
store-import-items = Items: { $done } / { $total }
quicky-intro = A single-use link to hand to an assistant or a teammate. Whoever claims it gets their own token, which goes away once it’s left unused.
# What a quick link will be, before it's made. $role is what it can do ("Can look"); $minutes and $days are already
# written out with their units ("15 minutes", "7 days").
quicky-summary = { $role } · claim within { $minutes } · removed after { $days } without use
# Shows the quick link's name, permissions, claim window and inactivity limit.
quicky-options = Options
# $name is the link's name; $at is the date and time after which it can't be claimed.
quicky-made = { $name }: send this link to whoever should have access. It works once, until { $at }.
quicky-limits = Use 1–1440 minutes to claim and 1–365 days of inactivity.
quicky-invalid = This link has expired, was revoked, or has already been claimed.
quicky-minutes = Minutes to claim
quicky-days = Days without use
quicky-make = Make a quick link
# In the list of tokens, for a quick link nobody has claimed yet.
quicky-expires = Waiting to be claimed, until { $at }
quicky-idle-note = Removed after { $days } days without use.
quicky-claim-hint = Claim once to receive your access token. Copy it before leaving this page.
quicky-claim = Claim token
unreal-epic = Connect Epic under Adding packs → Fab. Automatic downloads the Linux editor and runs pending exports.
quicky-title = Quick link
quicky-link = The quick link
quicky-api = API
news-quicky-access-title = { quicky-title }
news-quicky-access-body = { quicky-intro }
news-unreal-project-title = Unreal Editor
news-unreal-project-body = { unreal-epic } { unreal-browser-help } { settings-unreal-project-what }
https-browser-http = This browser is connected over HTTP.
https-proxy = A proxy or tunnel provides HTTPS for this browser.
https-server = Hoard’s HTTPS
unreal-browser-link = Epic ZIP download link
unreal-browser-help = If Epic requires a browser check, copy the Linux ZIP download link from its website. The link is not saved.
news-measured-views-title = { measured-heading }
news-measured-views-body = A model’s page shows it from six sides over a metric grid, with its size, a guessed material and weight, and a button under each view to make that side its front. Agents get the same picture over MCP.
news-pack-cards-title = Packs as cards
news-pack-cards-body = The packs page shows each pack as a card with a big cover and a bar of what it holds, kind by kind. A pack shows its status only while it isn’t ready, and the filters fit on one row, behind Filters on a phone.
news-quiet-tags-title = Only tags that narrow things down
news-quiet-tags-body = The sidebar leaves out a tag every result already has, like sfx while you look at sounds; one you picked stays. Above the grid, clips stacked on their file’s tile are counted apart from supporting files.
news-tidier-title = A tidier screen
news-tidier-body = The top bar, the foot of an asset’s details and the bar for picked assets each fit on one row, with the rest under ⋯. Previews open on the asset’s thumbnail instead of an empty box.
news-take-stacks-title = A file’s clips on one tile
news-take-stacks-body = When one file holds many animation clips, browsing shows them as one tile with how many there are. Search for a clip by name, or pick Show all in its details.
news-model-fronts-title = See models from the front
news-model-fronts-body = A button above the library shows every model from the side set as its front, so one facing the wrong way stands out.
news-hoardignore-title = Leave files out of a pack
news-hoardignore-body = Put a .hoardignore file in a pack’s folder, written like a .gitignore, and Hoard leaves the files it lists out of the library. They stay where they are.
observations-heading = Learned while using it
observations-what = What agents and people found out using this asset, kept for the next one. How sure each is comes from how many said the same.
observations-everywhere = everywhere
observations-agree =
    { $count ->
        [one] { $count } said this
       *[other] { $count } said this
    }
observations-disagree =
    { $count ->
        [one] { $count } said otherwise
       *[other] { $count } said otherwise
    }
observations-others = also said: { $values }
observations-all =
    { $count ->
        [one] { $count } observation
       *[other] All { $count } observations
    }
observations-retract = Retract
observations-retract-title = Take it back: it stays listed, marked retracted, and is left out of what’s known
observations-retracted = retracted
observations-promote = Make it a field
observations-promote-title = Set the asset’s own “{ $key }” field to this
observations-promoted = { $key } is now { $value }
observations-load-failed = Couldn’t load what was learned: { $error }
observations-failed = Couldn’t change it: { $error }
observations-evidence = Evidence:
error-observation-key = An observation needs a key, such as “pivot” or “clearance_m”.
error-observation-value = An observation needs a value, at most { $most } characters as JSON.
error-observation-not-found = There’s no observation { $id } on this asset.
news-observations-title = Agents remember what they learn
news-observations-body = When an agent finds something out using an asset (where its pivot is, how much room it needs, that it must stand against a wall), it can write it down over MCP, and the next agent sees it with the asset. Each asset’s page lists them under “Learned while using it”.
placement-heading = Placement
placement-what = Where it stands and what can stand on it, worked out from its shape for agents laying out scenes. They correct it, and write down how much room it needs, as observations.
placement-working = Working it out…
placement-failed = Couldn’t work out where it stands: { $error }
placement-footprint = Footprint
placement-contact = places touching the floor: { $count }
placement-pivot = its origin is { $height } above its lowest point
placement-clearance = Room needed
placement-side-front = front
placement-side-back = back
placement-side-left = left
placement-side-right = right
placement-side-top = above
placement-surfaces = Surfaces that could hold things
placement-surface-size = { $width } × { $depth }
placement-surface-height = { $height } up
placement-clear-above = { $height } clear above
placement-open-above = open above
placement-not-usable = can’t hold anything
placement-corrected = corrected
placement-none = No flat place facing up.
news-placement-title = What a model stands on, and what stands on it
news-placement-body = Hoard works out a model’s footprint and the flat places that could hold smaller things (their height, usable size and the room above) for agents laying out scenes, over MCP with get_placement and on a model’s page under Placement. Agents correct it, and write down how much room a model needs, as observations.
news-download-fold-title = The download buttons come last and fold away
news-download-fold-body = In an asset’s details, the download buttons now sit at the end of the list, after everything else, and fold down to their heading. This browser remembers whether you left them folded.
news-pieces-title = Each piece of a kit is a model of its own
news-pieces-body = A model file of separate named pieces, such as a kit of props, now shows each piece as a model of its own: found, drawn, measured and downloaded alone, and cut again whenever the file changes.
