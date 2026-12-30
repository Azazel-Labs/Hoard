## Galat server

error-account-not-found = akun tidak ditemukan
error-asset-gone = aset tidak ditemukan
error-asset-not-found = aset { $id } tidak ditemukan
error-blob-not-found = blob { $hash } tidak ditemukan
error-collection-not-found = koleksi { $id } tidak ditemukan
error-connection-not-found = koneksi tidak ditemukan
error-derivative-not-found = berkas turunan { $kind } dari { $id } tidak ditemukan
error-measured-no-object = Model ini tidak punya bagian bernama “{ $name }”. Isinya: { $names }
error-file-in-pack-not-found = { $path } di paket { $id } tidak ditemukan
error-site-not-a-page = hanya halaman web yang dibuka sebagai halaman
error-site-link-expired = alamat halaman ini sudah kedaluwarsa; buka lagi halamannya dari Hoard
error-format-not-found = format { $file } tidak ditemukan
error-frame-sheet-aseprite-only = hanya berkas Aseprite yang punya lembar bingkai
error-frame-sheet-frames = ini hanya punya satu bingkai, atau terlalu banyak untuk ditata
error-location-not-found = lokasi { $id } tidak ditemukan
error-maintenance-task-not-found = tugas pemeliharaan { $id } tidak ditemukan
error-open-upload-not-found = unggahan terbuka { $id } tidak ditemukan
error-original-not-found = berkas asli dari { $id } tidak ditemukan
error-pack-not-found = paket { $id } tidak ditemukan
error-preview-too-big = gambar ini terlalu besar untuk dibuatkan pratinjau ringan
error-project-not-found = proyek { $name } tidak ditemukan
error-saved-search-not-found = pencarian tersimpan { $id } tidak ditemukan
error-sign-in-first = masuk dulu (atau kirim token akses)
error-those-assets-not-found = aset-aset itu tidak ditemukan
error-thumbnail-not-found = gambar mini untuk { $id } tidak ditemukan
error-token-not-found = token tidak ditemukan
error-upload-not-found = unggahan { $id } tidak ditemukan
error-pack-needs-name = paket perlu nama
error-no-library = belum ada lokasi pustaka untuk menyimpan berkas: tambahkan lokasi terkelola di Pengaturan → Lokasi pustaka
error-upload-failed = unggahan gagal: { $reason }
error-upload-no-files = tidak ada berkas dalam unggahan
error-analyze-nothing-to-do = tidak ada yang perlu dikerjakan: rules=false dan LLM mati
error-too-many-assets = terlalu banyak aset dalam satu permintaan
error-change-not-found = perubahan itu tidak ada di riwayat aset ini
error-bulk-by-look = pencarian berdasarkan tampilan tidak bisa diedit sekaligus: pilih asetnya saja
error-too-many-items = terlalu banyak item dalam satu permintaan
error-not-a-hash = bukan hash hex blake3
error-merge-into-tag = into harus berupa tag
# A tag asked about isn't one: $text is what was given.
error-not-a-tag = "{ $text }" bukan tag
error-not-a-character = hanya karakter yang dapat menjadi tempat animasi kerangkanya diputar
# Putting a tag under a broader one would go round in a circle: $parent is already under $tag (or is it).
error-tag-parent-loop = { $parent } sudah ada di bawah { $tag }, jadi { $tag } tidak bisa ditaruh di bawahnya
error-nothing-to-merge = tidak ada yang perlu digabungkan
error-selection-size = berikan antara 1 dan { $max } ID aset
error-collection-needs-name = koleksi perlu nama
error-collection-exists = sudah ada koleksi bernama { $name }
error-collection-empty = koleksi { $name } kosong
error-song-not-found = lagu { $id } tidak ditemukan
error-song-not-a-part = { $id } bukan suara yang bisa menjadi bagian lagu ini
error-song-two-packs = semua bagian lagu harus ada dalam satu paket
error-song-too-few = sebuah lagu memerlukan setidaknya dua suara
error-song-section = { $section } bukan bagian dari susunan lagu: gunakan salah satu dari { $sections }
error-unit-not-found = entitas { $id } tidak ditemukan
error-unit-gone = entitas itu sudah tidak ada
error-unit-needs-name = entitas perlu nama
error-unit-exists = sudah ada entitas bernama { $name }
error-unit-main-taken = { $name } sudah punya aset utama ({ $asset }): beri aset itu peran lain dulu
error-conversion-failed = tidak dapat mengonversi ke { $format }: { $reason }
error-max-size = max harus pangkat dua dari 64 sampai 16384
error-replace-ext = ext harus ekstensi berkas yang pendek
error-empty-file = berkas kosong
error-imitation-silent = Tidak ada yang menonjol dari latar belakang dalam rekaman. Coba lagi lebih dekat ke mikrofon.
error-replace-duplicate = berkas hasil konversi sama dengan berkas yang sudah ada di paket; paketnya digabungkan ke berkas itu
error-ai-address = Alamat AI harus diawali http:// atau https://
error-hosted-key = Masukkan kunci API untuk { $provider }
error-hosted-address = Alamat layanan pencarian gambar harus diawali http:// atau https://
error-local-llm-action = action berupa list, download atau delete, dan dua yang terakhir memerlukan model
error-role = Peran berupa view, edit atau admin
error-admin-only = hanya admin yang dapat melakukan ini
error-view-only = akun ini hanya dapat melihat, tidak dapat mengubah apa pun: admin dapat mengubahnya di Pengaturan → Akun
error-portal-only = masuk ke portal untuk mengelola akun dan token
error-not-from-portal = permintaan ini tidak berasal dari portal Hoard
error-account-name = Pilih nama hingga 64 karakter
error-password-length = Gunakan kata sandi minimal { $min } karakter
error-too-many-codes = Terlalu banyak kode yang salah: tunggu { $seconds } detik
error-already-set-up = Sudah ada akun: silakan masuk
error-too-many-tries = Terlalu banyak percobaan yang salah: tunggu { $seconds } detik
error-directory-unavailable = Direktori tidak dapat memeriksa kata sandi Anda: { $reason }
error-password-elsewhere = Kata sandi Anda disimpan oleh direktori atau penyedia yang Anda gunakan untuk masuk
error-current-password = Kata sandi Anda saat ini tidak benar
error-account-source = Akun masuk lewat Hoard (internal), direktori (ldap) atau OAuth
error-account-exists = Sudah ada akun dengan nama itu
error-own-role = Admin lain dapat mengubah peran Anda
error-remove-self = Anda tidak dapat menghapus akun Anda sendiri selagi masuk dengan akun itu
error-token-name = Beri nama token sesuai yang akan memakainya, hingga 80 karakter
error-token-role = Token tidak dapat melakukan lebih dari akun yang membuatnya
error-wrong-setup-code = Itu bukan kode penyiapan yang diberikan ke server di HOARD_SETUP_CODE
error-wrong-password = Nama dan kata sandi itu tidak cocok
error-folder-missing = { $path } tidak ada (disk yang belum dipasang?)
error-s3-path = lokasi S3 berbentuk s3://bucket
error-s3-address = alamat S3 harus diawali http:// atau https://
error-s3-header = header S3 tambahan berbentuk Name=value, dan “{ $header }” tidak berbentuk begitu
error-keychain = tidak dapat menyimpannya di keychain sistem: { $reason }
error-not-built = salinan Hoard ini dibuat tanpa { $feature }
error-openai-auth-unreachable = tidak dapat menghubungi auth.openai.com
error-openai-unexpected = jawaban tak terduga dari OpenAI
error-openai-answered = OpenAI menjawab { $status }: { $reason }
error-chatgpt-id-token-not-jwt = token ID bukan JWT
error-chatgpt-id-token-issuer = token ID berasal dari { $issuer }, bukan { $expected }
error-chatgpt-id-token-audience = token ID ditujukan untuk aplikasi lain
error-chatgpt-id-token-expired = token ID sudah kedaluwarsa
error-chatgpt-id-token-nonce = token ID bukan milik proses masuk ini
error-chatgpt-no-state = alamatnya tidak memiliki state; salin seluruh alamat
error-chatgpt-not-started = proses masuk ini tidak dimulai di sini, atau dimulai lebih dari 15 menit yang lalu. Mulai lagi dari Pengaturan.
error-chatgpt-canceled = proses masuk dibatalkan
error-chatgpt-refused = ChatGPT menolak proses masuk: { $reason }
error-chatgpt-no-code = alamatnya tidak memiliki kode masuk; salin seluruh alamat
error-chatgpt-other-registration = ChatGPT menjawab untuk pendaftaran lain dari server ini; mulai proses masuk lagi
error-chatgpt-other-registration-desktop = ChatGPT menjawab untuk salinan Hoard yang lain; mulai proses masuk lagi
error-chatgpt-not-registered = ChatGPT belum selesai mendaftarkan Hoard; mulai proses masuk lagi
error-chatgpt-code-used = kode masuk sudah dipakai atau sudah kedaluwarsa; masuk lagi
error-chatgpt-refused-code = ChatGPT menolak proses masuk ({ $code })
error-chatgpt-no-id-token = ChatGPT tidak mengirim token ID
error-chatgpt-plan-not-allowed = Sudah masuk, tetapi penggunaan langganan tidak diizinkan. Masuk lagi dan izinkan, atau gunakan kunci API.
error-chatgpt-problem = ChatGPT: { $problem }
error-chatgpt-not-signed-in = belum masuk ke ChatGPT; masuk dari Pengaturan → Penandaan AI
error-chatgpt-refresh-later = ChatGPT tidak dapat memperbarui proses masuk saat ini ({ $code }); akan dicoba lagi nanti
error-chatgpt-signed-out-problem = ChatGPT mengeluarkan server ini ({ $code }). Masuk lagi agar tetap dapat memberi tag dengan langganan Anda.
error-chatgpt-signed-out-problem-desktop = ChatGPT mengeluarkan Hoard ({ $code }). Masuk lagi agar tetap dapat memberi tag dengan langganan Anda.
error-chatgpt-signed-out = ChatGPT mengeluarkan server ini ({ $code }); masuk lagi dari Pengaturan → Penandaan AI
error-chatgpt-signed-out-desktop = ChatGPT mengeluarkan Hoard ({ $code }); masuk lagi dari Pengaturan → Penandaan AI
error-openai-api-unreachable = tidak dapat menghubungi api.openai.com
error-openai-broke-off = balasan dari OpenAI terputus
error-chatgpt-kept-refusing = OpenAI terus menolak proses masuk ChatGPT; masuk lagi dari Pengaturan → Penandaan AI
error-chatgpt-request-failed = permintaan gagal
error-chatgpt-cut-off = balasan terpotong ({ $reason })
error-chatgpt-cut-off-no-reason = balasan terpotong (tanpa alasan)
error-openai-ended-early = balasan dari OpenAI berakhir sebelum lengkap
error-chatgpt-usage-limit = jatah pemakaian langganan ChatGPT Anda untuk Hoard sudah habis untuk saat ini. Lihat atau ubah batasnya di { $url }
error-chatgpt-not-eligible = akun atau workspace ChatGPT ini tidak dapat memakai langganannya di aplikasi lain. Gunakan kunci API.
error-chatgpt-usage-unavailable = ChatGPT tidak dapat memeriksa pemakaian langganan saat ini; akan dicoba lagi nanti
error-chatgpt-unsupported = pemakaian langganan ChatGPT tidak mendukung { $param } dengan model ini
error-chatgpt-unsupported-images = pemakaian langganan ChatGPT tidak mendukung { $param } dengan model ini; pilih model yang menerima gambar, atau matikan pengiriman gambar mini
error-chatgpt-unsupported-part = pemakaian langganan ChatGPT tidak mendukung sebagian permintaan dengan model ini
error-chatgpt-port = port adalah port yang dipakai browser untuk menjangkau Hoard
error-chatgpt-paste-address = tempel seluruh alamat, yang diawali http://127.0.0.1
error-too-many-hashes = paling banyak { $max } hash sekaligus
error-credits-pack = paket { $key }
error-credits-collection = koleksi { $key }
error-format-too-long = formatnya terlalu panjang
error-not-started = server belum dimulai
error-not-started-desktop = Hoard belum dimulai
error-not-format-file = bukan berkas format: { $name }
error-format-name = nama perlu huruf atau angka dari A sampai Z atau 0 sampai 9
error-format-miss-name = berkas format tidak menerima { $file }
error-format-miss-store = format tidak menerima { $file } untuk toko (lihat require)
error-format-miss-title = format tidak menemukan judul di { $file }
error-cant-download-as = berkas .{ $ext } tidak dapat diunduh sebagai { $format }
error-only-images-resize = hanya gambar yang dapat diubah ukurannya
error-https-no-certificate = Tempel atau unggah sertifikat dan kuncinya terlebih dahulu
error-https-no-cert-found = Sertifikat tidak ditemukan: tempel teks yang diawali -----BEGIN CERTIFICATE-----
error-https-no-key-found = Kunci privat tidak ditemukan: tempel teks yang diawali -----BEGIN PRIVATE KEY-----
error-https-several-keys = Ada lebih dari satu kunci privat: tempel hanya kunci yang cocok dengan sertifikat
error-https-key-password = Kunci dilindungi kata sandi: berikan kunci tanpa kata sandi (openssl pkey -in key.pem -out plain.pem)
error-https-cert-not-pem = Sertifikat bukan PEM yang valid
error-https-key-not-pem = Kunci privat bukan PEM yang valid
error-https-key-mismatch = Kunci tidak cocok dengan sertifikat. Jika Anda memberikan rantai, letakkan sertifikat server Anda di urutan pertama
error-https-unusable = Sertifikat atau kunci tidak dapat dipakai
error-https-expired = Sertifikat ini kedaluwarsa pada { $date }
error-https-not-yet-valid = Sertifikat ini belum berlaku sampai { $date }
error-https-unreadable = Itu bukan sertifikat yang dapat dibaca Hoard
error-https-bad-name = “{ $name }” bukan alamat yang dapat dimuat sertifikat
error-https-test-timed-out = koneksi uji kehabisan waktu
error-https-test-failed = koneksi uji gagal
error-https-no-ca = Hoard belum membuat otoritas sertifikatnya
error-https-unavailable = HTTPS tidak tersedia di server ini
error-https-certificate-mode = Sertifikat diperlukan untuk “Sertifikat saya”
error-https-test = Sertifikat tidak berfungsi dalam koneksi uji: { $reason }
error-nothing-to-retry = tidak ada yang dapat dicoba lagi di sana
error-ai-unreachable = tidak dapat menghubungi { $url }
error-ai-key-refused = { $url } menolak kunci API ({ $status })
error-ai-answered = { $url } menjawab { $status }: { $reason }
error-ai-not-json = { $url }/models tidak menjawab dengan JSON
error-model-server-refused = server model: { $reason }
error-no-model-server = tidak ada server model yang menjawab di { $url }
error-not-llama-router = { $url } bukan server llama.cpp dalam mode router, jadi tidak dapat mengunduh model
error-model-download = tidak dapat mengunduh { $model }: { $reason }
error-model-delete = tidak dapat menghapus { $model }: { $reason }
error-unknown-kind = jenis aset { $kind } tidak dikenal
error-watched-is-folder = lokasi pantauan adalah folder di server ini
error-cant-reach = tidak dapat menjangkau { $path }: { $reason }
error-folder-full-path = berikan path lengkap folder
error-cant-create = tidak dapat membuat { $path }
error-cant-write = tidak dapat menulis ke { $path }
error-cant-read = tidak dapat membaca { $path }
error-overlaps-location = itu bertumpang tindih dengan lokasi { $name } ({ $path })
error-overlaps-data = itu bertumpang tindih dengan folder data Hoard ({ $path })
error-overlaps-cache = itu bertumpang tindih dengan folder cache Hoard ({ $path })
error-not-watched = { $name } bukan folder pantauan
error-watched-no-kinds = folder pantauan tidak menerima berkas baru, jadi tidak ada jenis yang bisa diubah
error-keep-catch-all = jadikan lokasi lain sebagai lokasi penampung
error-location-holds-files = { $name } masih berisi berkas: pindahkan dulu ke lokasi lain (POST /api/admin/locations/{ $id }/empty)
error-location-unreachable = { $name } tidak dapat dijangkau, jadi Hoard tidak tahu apakah lokasi itu masih berisi berkas
error-relocate-running = berkas sedang dipindahkan antarlokasi; coba lagi setelah selesai
error-watched-not-moved = { $name } adalah folder pantauan: Hoard tidak memindahkan berkasnya
error-no-other-location = tidak ada lokasi pustaka lain untuk tujuan pemindahan berkas: tambahkan dulu
error-full-path = berikan path lengkap
error-pick-folder = pilih folder
error-task-running = “{ $task }” sudah berjalan
error-job-cant-stop = “{ $job }” tidak dapat dihentikan setelah dimulai
error-job-not-found = tugas itu sudah tidak menunggu atau berjalan lagi
error-task-cant-stop = “{ $task }” tidak dapat dihentikan di tengah jalan
error-task-not-running = “{ $task }” tidak sedang berjalan
error-token-account-gone = akun token ini sudah tidak ada, jadi token ini tidak punya favorit atau pencarian
error-favorites-too-many = paling banyak 10.000 sekaligus
error-saved-search-name = pencarian tersimpan perlu nama paling banyak 80 karakter
error-saved-search-too-long = pencarian itu terlalu panjang untuk disimpan
error-hoard-seen = harta karun dapat mencatat paling banyak 32 jenis aset, masing-masing dinamai dengan huruf kecil
error-news-seen = yang baru dapat mencatat paling banyak 256 hal yang sudah dilihat, masing-masing dinamai dengan huruf kecil, angka, dan tanda hubung
error-texture-pattern-map = Pola nama tekstur perlu { "{" }map{ "}" }, atau semua map dari satu material akan mendapat nama yang sama
error-texture-pattern-fields = Pola nama tekstur dapat memakai { "{" }name{ "}" }, { "{" }map{ "}" } dan { "{" }size{ "}" }
error-texture-name-chars = Nama tekstur tidak boleh berisi < > : " / \ | ? atau *
error-texture-map-type = Tidak ada jenis map bernama { $role }
server-role-base-color = warna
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
server-role-specular = spekular
server-role-opacity = opasitas
server-role-emissive = emisif
server-role-translucency = translusensi
error-texture-suffix-missing = Beri akhiran untuk map { $map }
error-texture-suffix-chars = Akhiran untuk map { $map } tidak boleh berisi < > : " / \ | ? atau *
error-texture-ending-missing = Setiap akhir nama buatan sendiri perlu akhir nama yang dicari
error-texture-ending-chars = Akhir nama buatan sendiri tidak boleh berisi < > : " / \ | ? atau *
error-texture-ending-twice = { $ending } ada dua kali dalam akhir nama Anda
error-oauth-no-client-id = Tautan ini tidak memiliki client_id.
error-oauth-unknown-app = Aplikasi ini tidak (lagi) terdaftar di sini. Mulai menghubungkan lagi dari aplikasi.
error-oauth-redirect = Aplikasi meminta dikembalikan ke alamat yang tidak didaftarkannya.
error-oauth-response-type = Hoard hanya memberikan kode masuk (response_type=code).
error-oauth-pkce = Aplikasi harus memakai PKCE dengan S256 untuk masuk ke Hoard.
error-light-preview-images = hanya gambar yang memiliki pratinjau ringan
error-no-light-preview = tidak ada pratinjau ringan: { $reason }
error-no-frame-sheet = tidak ada lembar bingkai: { $reason }
error-thumbnail-source = sumber gambar mini tidak dikenal: { $source }
error-thumbnail-too-big = gambar itu terlalu besar untuk gambar mini
error-thumbnail-models-only = hanya model yang menerima gambar mini yang digambar oleh browser
error-motion-2d-only = hanya animasi 2D yang menerima thumbnail bergerak yang direkam oleh browser
error-not-a-picture = bukan gambar yang dapat dibaca Hoard: { $reason }
error-project-name = proyek perlu nama paling banyak 200 karakter
error-project-too-big = paling banyak satu juta aset dalam satu proyek
error-project-too-many-at-once = paling banyak 100.000 sekaligus
error-server-name = Pilih nama hingga { $max } karakter, dalam satu baris
error-tool-setting = { $tool }: pilih mati, otomatis, atau berikan path
error-ai-model = Pilih model yang harus dipakai layanan AI
error-public-address = Alamat publik harus diawali http:// atau https://
error-update-hook-address = Alamat yang dipanggil untuk pembaruan harus diawali http:// atau https://
error-update-hook-auth = Header Authorization tidak boleh berisi baris baru atau karakter kontrol lainnya
error-no-soundfont = Tidak ada SoundFont di { $path } pada server
error-no-soundfont-desktop = Tidak ada SoundFont di { $path }
error-soundfont-bad = { $name } bukan SoundFont yang bisa dipakai MIDI: { $reason }
error-workers = Pekerja latar belakang: antara 1 dan { $max }
error-unreal-workers = Konversi Unreal sekaligus: antara 1 dan { $max }
error-workers-free-memory = Memori bebas untuk setiap tugas tambahan: paling banyak { $max }%
error-db-log-limit = Log basis data: minimal { $min }, atau 0 untuk tidak pernah
# Refusing to resume paused background work. $free and $need are sizes such as "1.2 GB".
error-resume-low-disk = Hanya tersisa { $free }. Kosongkan setidaknya { $need }, lalu lanjutkan.
error-resume-cache-full = Cache Hoard masih di batasnya: { $used } dari { $limit }. Naikkan batasnya di Pengaturan → Performa, atau kosongkan ruang, lalu lanjutkan.
error-ai-batch = Aset per permintaan AI: antara 1 dan 200
error-conversion-cache = Unduhan hasil konversi: minimal 100 MB
error-cache-limit = Batas cache: minimal { $min }
error-motion-fps = gambar mini bergerak diputar pada 12, 24, atau 30 bingkai per detik
error-thumb-size = gambar mini berukuran 128 atau 256 piksel
error-backup-keep = Cadangan terjadwal: simpan 1 sampai { $max }
error-backup-copy-to = Cadangan terjadwal: { $path } bukan folder di server (tulis jalur lengkapnya)
error-conversion-keep-days = Aturan konversi: simpan berkas asli selama 1 sampai { $max } hari
error-conversion-target = Aturan konversi: Hoard tidak dapat mengonversi berkas ke { $format }
error-conversion-no-source = Aturan konversi: setiap aturan memerlukan setidaknya satu format untuk dikonversi
# $ext is a file extension, like obj; $format is what it would become, like glb.
error-conversion-source = Aturan konversi: berkas .{ $ext } tidak dapat dikonversi ke { $format }
error-conversion-twice = Aturan konversi: .{ $ext } ada di dua aturan
error-conversion-cant-undo = Berkas ini tidak dikonversi oleh aturan, atau berkas aslinya sudah dihapus.
error-conversion-path-taken = Sekarang ada berkas lain di { $path }, jadi berkas asli tidak dapat dikembalikan ke sana.
error-limits-zero = Batas tidak boleh nol
error-settings-object = seharusnya objek JSON berisi pengaturan
error-bad-setting = pengaturan tidak valid: { $reason }
error-auth-default-role = Peran bawaan berupa view, edit atau admin
error-auth-session-hours = Sesi berlangsung antara 1 jam dan satu tahun
error-auth-settings = pengaturan autentikasi tidak valid: { $reason }
error-ldap-settings = pengaturan LDAP tidak valid: { $reason }
error-ldap-no-server = Tambahkan alamat server direktori
error-ldap-base-dn = Sebutkan tempat entri orang-orang berada (base DN)
error-ldap-username-attribute = Sebutkan atribut yang berisi nama untuk masuk
error-ldap-bind-dn = Berikan akun yang mencari orang, atau cari mereka secara anonim
error-ldap-ca-cert = Otoritas sertifikat bukan sertifikat PEM (-----BEGIN CERTIFICATE-----)
error-ldap-empty-server = Alamat server direktori kosong
error-ldap-server-form = { $server }: alamat server direktori berbentuk host:port, ldap://… atau ldaps://…
error-ldap-not-starttls = { $server }: itu LDAPS, bukan StartTLS
error-ldap-no-certificate = tidak ada sertifikat di dalamnya
error-ldap-password-again = Berikan lagi kata sandi akun yang mencari orang: kata sandi tersimpan hanya dikirim ke server tempat kata sandi itu diberikan
error-ldap-unreachable = tidak ada server direktori yang dapat dijangkau ({ $reasons })
error-ldap-no-anonymous = direktori tidak mengizinkan pencarian orang secara anonim ({ $reason })
error-ldap-bind-failed = akun yang mencari orang tidak dapat masuk ({ $reason })
error-ldap-search = mencari { $name } di bawah { $base }
error-ldap-group-search = mencari grup milik { $name } di bawah { $base }
error-ldap-several = { $count } entri di direktori cocok dengan { $name }: persempit filter pengguna
error-ldap-password-check = direktori tidak mau memeriksa kata sandi { $name } ({ $reason })
error-ldap-wrong-password = Direktori tidak mengenal { $name } dengan kata sandi itu
error-oauth-client-id = Berikan client ID yang dibuat penyedia untuk Hoard
error-oauth-addresses = Alamat otorisasi dan token harus diawali https://
error-oauth-userinfo-address = Alamat info pengguna harus diawali https://
error-oauth-username-claim = Sebutkan claim yang berisi nama orang tersebut
error-oauth-secret-again = Berikan lagi client secret: yang tersimpan hanya dikirim ke alamat token tempat client secret itu diberikan
error-oauth-issuer = Issuer harus diawali https://
error-oauth-discovery-unreachable = Tidak dapat menghubungi { $url }: { $reason }
error-oauth-discovery-status = { $url } menjawab { $status }
error-oauth-discovery-bad = { $url } bukan dokumen discovery
error-oauth-discovery-incomplete = { $url } tidak menyebutkan alamat otorisasi dan token
error-signin-no-group = { $name } tidak berada dalam grup yang boleh memakai Hoard
error-signin-other-source = Sudah ada akun Hoard bernama { $name } yang masuk dengan cara lain
error-signin-other-subject = Sudah ada akun Hoard bernama { $name } untuk orang lain di penyedia
error-signin-no-account = { $name } belum memiliki akun Hoard: admin dapat menambahkannya di Pengaturan → Akun
error-signin-bad-name = Nama itu tidak dapat dijadikan akun Hoard (hingga 64 karakter)
error-oauth-off = Masuk dengan OAuth belum diaktifkan
error-oauth-bad-authorization-address = alamat otorisasi tidak valid
error-oauth-refused = Penyedia tidak memasukkan Anda: { $reason }
error-oauth-no-code = Penyedia mengembalikan Anda tanpa proses masuk
error-oauth-expired = Proses masuk itu terlalu lama atau dimulai di tempat lain: coba lagi
error-oauth-no-claim = Penyedia tidak menyebutkan siapa Anda (tidak ada claim { $claim })
error-oauth-no-sub = Penyedia tidak menyebutkan siapa Anda (tidak ada claim sub atau id)
error-oauth-token-unreachable = tidak dapat menghubungi alamat token penyedia
error-oauth-token-refused = Penyedia tidak mau menyelesaikan proses masuk: { $reason }
error-oauth-no-access-token = penyedia tidak mengirim token akses
error-oauth-userinfo-unreachable = tidak dapat menghubungi alamat info pengguna penyedia
error-oauth-userinfo-refused = Penyedia tidak mau menyebutkan siapa yang masuk ({ $status })
error-oauth-userinfo-not-json = info pengguna dari penyedia bukan JSON
error-format-no-name = name kosong
error-format-no-files = files kosong: sebutkan berkas yang dibaca format, misalnya ["*.json"]
error-format-empty-selector = kosong
error-format-unopened-bracket = kurung tutup tanpa kurung buka
error-format-unclosed-bracket = ada kurung yang tidak ditutup
error-format-empty-step-dots = langkah kosong (dua titik berurutan, atau titik di salah satu ujung)
error-format-unclosed-except = !( tidak ditutup
error-format-unclosed-filter = [ tidak ditutup
error-format-after-filters = { $rest } setelah key dan filter milik { $step }
error-format-except-needs-glob = !(…) diletakkan setelah key yang berisi *
error-format-except-not-glob = !(…) diletakkan setelah key yang berisi *, bukan { $key }
error-format-empty-step = langkah kosong
error-format-not-a-filter = [{ $filter }] bukan filter: gunakan [], [key=value|other], [array], [string], [number], [bool] atau [object]
error-format-filter-needs-value = [{ $filter }] memerlukan key dan value
error-store-search-empty = tidak ada yang dicari; ketik nama paket
error-update-hook-not-set = tetapkan dulu alamat yang akan dipanggil
error-upload-stalled = unggahan { $path } macet; kirim lagi bagian itu
error-upload-busy = { $path } sedang ditulis
error-upload-incomplete = { $count } berkas belum lengkap, misalnya { $files }
error-upload-no-files-listed = tidak ada berkas
error-upload-not-part = { $path } bukan bagian dari unggahan { $id }, atau unggahan sudah ditutup
error-bad-path = path tidak valid
error-upload-part-offset = { $offset } bukan posisi awal bagian dari { $path }
error-upload-interrupted = unggahan terputus: { $reason }
error-upload-part-long = bagian { $part } dari { $path } lebih panjang dari { $len } byte
error-upload-part-short = bagian { $part } dari { $path }: diterima { $got } byte, seharusnya { $len }
error-upload-file-long = { $path } lebih besar dari yang dinyatakan
error-upload-file-short = { $path }: diterima { $got } byte, seharusnya { $len }
error-upload-complete = unggahan sudah selesai
error-already-imported = sudah diimpor sebagai "{ $name }"

## Teks server

server-store-place-readme = README
server-store-place-folders = folder
server-store-why-linked = Ditautkan di { $place } paket
server-store-why-same-title = Judulnya sama dengan { $place } paket
server-store-why-by = Oleh { $author }, disebutkan di { $place } paket
server-store-why-meshes = Jumlah mesh kira-kira sama dengan paket ({ $count })
server-store-why-textures = Jumlah tekstur kira-kira sama dengan paket ({ $count })
server-chatgpt-revoke-failed = Sudah keluar di sini, tetapi OpenAI tidak dapat diberi tahu. Untuk memastikan, putuskan Hoard di ChatGPT Settings → Security and login → Sign in with ChatGPT.
server-chatgpt-signed-in-title = Sudah masuk ke ChatGPT
server-chatgpt-signed-in = Hoard sudah masuk. Penandaan AI kini dapat memakai langganan ChatGPT Anda.
server-chatgpt-signed-in-as = Hoard sudah masuk sebagai { $email }. Penandaan AI kini dapat memakai langganan ChatGPT Anda.
server-chatgpt-not-finished-title = Proses masuk belum selesai
server-chatgpt-other-computer = Jika Anda memulai proses masuk dari Hoard di komputer lain, salin alamat halaman ini dari bilah alamat dan tempelkan ke Pengaturan Hoard di sana.
server-back-to-settings = Kembali ke Pengaturan
server-issues-pack = Paket yang tidak dapat ditambahkan
server-issues-pack-blurb = Hapus paket lalu tambahkan lagi, atau buka untuk melihat isinya.
server-issues-damaged = Berkas tersimpan yang rusak atau hilang
server-issues-damaged-blurb = Ditemukan oleh “Periksa kerusakan berkas”. Pulihkan dari cadangan atau tambahkan lagi paketnya, lalu jalankan “Periksa kerusakan berkas” lagi.
server-issues-folder = Folder pantauan yang tidak dapat dibaca
server-issues-folder-blurb = Paketnya dibiarkan apa adanya sampai folder dapat dibaca lagi.
server-issues-missing = Paket pantauan yang foldernya hilang
server-issues-missing-blurb = Setiap paket disimpan selama 3 hari untuk berjaga-jaga jika foldernya hanya sedang offline, lalu dihapus.
server-issues-job = Pekerjaan latar belakang yang gagal
server-issues-job-blurb = Mencoba lagi akan menjalankan pekerjaan dari awal.
server-issues-file = Berkas yang tidak dapat dibuka
server-issues-file-blurb = Hoard tidak dapat membuka atau menyimpannya. Paket pantauan mencobanya lagi pada pemindaian berikutnya; berkas yang sudah ada di pustaka tetap menyimpan isi sebelumnya.
server-issues-unpack = Arsip yang tidak dapat dibongkar
server-issues-unpack-blurb = Masing-masing disimpan di paketnya sebagai berkas biasa, jadi isinya tidak ada di pustaka.
server-issues-read = Berkas yang tidak dapat dipahami Hoard
server-issues-read-blurb = Berkas itu ada di pustaka, tetapi tanpa info, tag, atau gambar mini yang didapat dari membacanya.
server-issues-render = Model yang gagal dirender oleh perender gambar mini
server-issues-render-blurb = Model itu tidak punya gambar mini. Membukanya di penampil mungkin tetap berhasil, dan dapat menyimpan gambar mini.
server-issues-convert = Model yang tidak dapat dikonversi Blender
server-issues-convert-blurb = Model itu tidak punya salinan GLB, jadi tidak dapat ditampilkan dalam 3D.
server-issues-unreal = Paket Unreal yang tidak dapat dikonversi
server-issues-unreal-blurb = Halaman Unreal milik paket berisi paket Unreal lainnya.
server-issues-reformat = Berkas yang tidak dapat dikonversi oleh aturan konversi
server-issues-reformat-blurb = Berkas tersebut dibiarkan seperti semula.
server-issues-materials = Paket yang materialnya tidak dapat dikenali
server-issues-materials-blurb = Semua teksturnya ada; hanya saja tidak dikelompokkan menjadi material.
server-issues-material-thumb = Material tanpa gambar mini
server-issues-material-thumb-blurb = Materialnya ditemukan, tetapi pratinjaunya tidak dapat digambar.
server-issues-store-files = Berkas toko yang tidak dapat dibaca
server-issues-store-files-blurb = Berkas dari toko asal paket, seperti JSON Megascans, yang memberi nama dan tag pada paket.
server-issues-scan-again = Pindai lagi
server-issues-retry = Coba lagi
server-issues-reanalyze = Analisis ulang paket
server-issues-convert-again = Konversi lagi
server-issues-look-again = Cari lagi
server-issues-read-again = Baca lagi
server-issues-blob-missing = Berkas tersimpan sudah hilang.
server-issues-blob-damaged = Berkas tersimpan tidak cocok dengan yang disimpan: berkasnya rusak.
server-issues-folder-gone = Folder “{ $folder }” tidak ditemukan.
server-job-a-pack = sebuah paket
server-job-ingest = Memasukkan { $pack }
server-job-retag = Memberi tag ulang { $pack }
server-job-llm-tag = Memberi tag { $pack } dengan AI
server-job-convert = Mengonversi { $pack } dengan Blender
server-job-unreal = Mengonversi paket Unreal di { $pack }
server-job-reformat = Mengonversi berkas di { $pack } sesuai aturan konversi
server-job-scan = Memindai folder pantauan
server-job-relocate = Memindahkan berkas antarlokasi pustaka
server-job-looks = Menentukan warna dan tampilan
server-job-sounds = Mendengarkan suara
server-job-embed = Mempelajari isi gambar
server-job-hear = Mempelajari bunyi suara
server-job-materials = Mencari material di { $pack }
server-job-songs = Mencari lagu di { $pack }
server-job-read-files = Membaca berkas { $pack }
server-job-measure = Mengukur model di { $pack }
server-job-see-through = Menggambar ulang gambar tembus pandang di { $pack }
server-job-placement = Menghitung letak model
server-job-store-lookup = Mencari halaman toko
server-maintenance-backup = Cadangkan basis data
server-maintenance-backup-blurb = Salinan basis data yang konsisten (paket, tag, catatan, koleksi, dan Pengaturan) di folder backups di sebelahnya. Berkas pustaka tidak termasuk: berkas itu tidak pernah berubah setelah disimpan, jadi sinkronisasi berkas apa pun dapat mencadangkannya.
server-maintenance-scrub = Periksa kerusakan berkas
server-maintenance-scrub-blurb = Membaca kembali setiap berkas tersimpan dan mencocokkannya dengan sidik jarinya, untuk menemukan berkas yang rusak atau hilang dari disk atau NAS. Butuh waktu lama untuk pustaka yang besar.
server-maintenance-reanalyze = Analisis ulang semua paket
server-maintenance-reanalyze-blurb = Membaca lagi setiap berkas dengan versi Hoard ini: gambar mini, pratinjau, detail, dan tag aturan dibuat ulang. Suntingan Anda sendiri tetap ada; AI tidak ditanya lagi.
server-maintenance-clear-cache = Hapus cache konversi
server-maintenance-clear-cache-blurb = Membuang berkas yang disimpan dari konversi “Unduh sebagai” (dibuat lagi saat diminta berikutnya) dan sisa pekerjaan yang terputus.
server-maintenance-gc = Hapus berkas yang tidak dipakai
server-maintenance-gc-blurb = Menghapus berkas tersimpan yang tidak dirujuk apa pun lagi, seperti berkas dari paket yang sudah dihapus permanen.
server-update-no-address = belum ada alamat yang ditetapkan untuk dipanggil
server-update-no-answer = tidak ada jawaban dalam 30 detik

## Pengaturan: Tampilan

appearance-language = Bahasa
appearance-language-auto = Bahasa browser ({ $name })
appearance-scheme = Terang atau gelap
appearance-scheme-system = Sistem
appearance-size-section = Teks dan jarak
appearance-text-size = Ukuran teks
appearance-text-small = Kecil
appearance-text-normal = Normal
appearance-text-large = Besar
appearance-density = Jarak
appearance-density-comfortable = Lega
appearance-density-compact = Rapat
appearance-tiles = Ubin
appearance-tiles-what = Apa yang ditampilkan setiap ubin di pustaka selain gambarnya.
appearance-tile-names = Nama
appearance-tile-details = Jenis dan ukuran (piksel, durasi, segitiga)
appearance-tile-badges = Jenis file di atas gambar
appearance-tile-motion = Putar animasi saat penunjuk berada di atasnya
appearance-tile-motion-always = Putar animasi terus-menerus, tidak hanya di bawah penunjuk
appearance-top-bar = Bilah atas
appearance-top-bar-what = Sembunyikan yang tidak Anda pakai. / tetap membuka kotak pencarian, dan { $keys } tetap membuka palet perintah.
appearance-top-activity = Pekerjaan latar belakang
appearance-top-theme = Sakelar terang dan gelap
appearance-top-mic = Mikrofon di kotak pencarian, untuk mencari suara dengan menirukannya
appearance-top-slash = Petunjuk / di kotak pencarian
appearance-top-palette = Tombol palet perintah ({ $keys })
appearance-news = Yang baru
appearance-news-what = Hal baru di Hoard diberi titik emas berkilau sampai Anda melihatnya, dan bilah atas mengumpulkannya di satu tempat. Apa yang sudah Anda lihat tersimpan di akun Anda.
appearance-news-point-out = Tandai hal baru

## Root

root-unreachable = Tidak dapat menghubungi server Hoard: { $error }
root-unreachable-desktop = Hoard tidak merespons: { $error }
root-desktop-reopen = Jendela ini telah keluar. Tutup Hoard lalu buka lagi untuk melanjutkan.
root-try-again = Coba lagi
root-lazy-connect = koneksi aplikasi
window-minimize = Minimalkan
window-maximize = Maksimalkan
window-restore = Pulihkan
window-close = Tutup

## Aplikasi: pustaka, bilah atas, dan filter

app-lazy-settings = pengaturan
app-lazy-archive = arsip
app-lazy-shortcuts = pintasan
app-lazy-setup = penyiapan
app-lazy-explorer = penjelajah mesh
app-lazy-palette = palet perintah
app-lazy-bulk-edit = pengeditan massal
app-lazy-news = yang baru
app-lazy-pack-details = detail paket
app-theme-system = Ikuti tema sistem
app-theme-light = Tema terang
app-theme-dark = Tema gelap
app-color-red = Merah
app-color-orange = Oranye
app-color-yellow = Kuning
app-color-green = Hijau
app-color-teal = Hijau kebiruan
app-color-blue = Biru
app-color-purple = Ungu
app-color-pink = Merah muda
app-color-brown = Cokelat
app-color-sand = Pasir
app-color-gray = Abu-abu
app-color-slate = Abu-abu batu
app-color-black = Hitam
app-color-white = Putih
app-color-swatch = { $color }: aset yang banyak mengandung warna { $lower }
app-color-any = Warna apa saja
app-color-pick = Pilih warna apa saja
app-color = Warna
app-music = Musik
app-tempo = BPM
app-tempo-min = dari
app-tempo-max = sampai
app-tempo-min-title = Musik dengan tempo ini atau lebih cepat, dalam ketukan per menit (setengah atau dua kalinya juga dihitung)
app-tempo-max-title = Musik dengan tempo ini atau lebih lambat, dalam ketukan per menit
app-key = Kunci nada
app-key-any = Kunci nada apa saja
app-key-major = Mayor
app-key-minor = Minor
app-key-mix = Dan kunci nada yang cocok dimiks dengannya
app-key-mix-title = Relatif mayor atau minornya dan kunci nada satu kuint di atas dan di bawahnya, yang dimiks DJ dengannya
app-imitation-placeholder = whooom, pew, krssh
app-imitation-title = Tulis bunyi suara seperti kamu mengejanya: suara yang mirip muncul lebih dulu
app-imitation-record = Buat bunyinya ke mikrofon: suara yang mirip muncul lebih dulu
app-imitation-stop = Berhenti merekam
app-imitation-heard = Bunyimu
app-imitation-mic-failed = Tidak bisa merekam dari mikrofon: { $error }
app-retry = Coba lagi
app-undo = Urungkan
app-search-failed = Pencarian gagal: { $error }
app-unreachable = Tidak dapat menghubungi server: { $error }
app-unreachable-desktop = Hoard tidak merespons: { $error }
app-forget-project-title = Lupakan { $name }?
app-forget-project-body = Hoard berhenti mencantumkannya di tempat { $count } asetnya dipakai, sampai hoard sync berikutnya memberi tahu lagi. Tidak ada yang berubah di proyek.
app-forget-project-confirm = Lupakan
app-forget-project-failed = Tidak dapat melupakan { $name }: { $error }
app-forget-project-label = Lupakan proyek { $name }
app-forget-project = Lupakan proyek ini
app-save-name-like = mirip { $name }
app-save-name-favorites = favorit
app-search-saved = “{ $name }” disimpan: ada di Filter, di bawah Milik Anda
app-search-updated = “{ $name }” diperbarui
app-rank-alike = Paling mirip
app-rank-color = Paling banyak warnanya
app-rank-match = Paling cocok
app-rank-imitation = Paling mirip
app-sort = Urutkan
app-sort-name = Nama
app-sort-created = Dibuat
app-sort-updated = Diperbarui
app-sort-size = Ukuran
app-sort-rating = Peringkat
app-sort-newest-first = Terbaru dulu
app-sort-oldest-first = Terlama dulu
app-sort-a-to-z = A ke Z
app-sort-z-to-a = Z ke A
app-sort-largest-first = Terbesar dulu
app-sort-smallest-first = Terkecil dulu
app-sort-best-rated-first = Peringkat tertinggi dulu
app-sort-lowest-rated-first = Peringkat terendah dulu
app-collection-added = { $count } aset ditambahkan ke { $name }
app-collection-add-failed = Tidak dapat menambahkan ke koleksi: { $error }
app-collection-removed = { $count } dikeluarkan dari { $name }
app-collection-remove-failed = Tidak dapat mengeluarkan dari koleksi: { $error }
app-unit-added =
    { $count ->
       *[other] { $count } aset
    } ditambahkan ke { $name }
app-unit-removed = { $count } dikeluarkan dari { $name }
app-unit-made =
    Entitas { $name } dibuat dari { $count ->
       *[other] { $count } aset
    }
app-unit-show = Tampilkan
app-ns-subject = Subjek
app-ns-style = Gaya
app-ns-theme = Tema
app-ns-material = Material
app-ns-map = Map PBR
app-ns-color = Warna
app-ns-mood = Suasana
app-ns-genre = Genre
app-ns-license = Lisensi
app-ns-res = Resolusi
app-ns-duration = Durasi
app-ns-poly = Jumlah poligon
app-ns-format = Format
app-ns-weight = Bobot
app-ns-tech = Teknis
app-ns-blender = Versi Blender
app-ns-depth = Kedalaman bit
app-ns-ucs = Kategori suara (UCS)
app-ns-bpm = Tempo
app-ns-root = Nada dasar
app-ns-level = Kenyaringan
app-ns-ue = Kelas Unreal
app-ns-engine = Engine
app-ns-extracted = Sumber yang dipulihkan
app-ns-script = Sistem tulisan
app-bulk-failed = Tidak dapat mengubah { $count } aset itu: { $error }
# Copying the tags of the asset with the keyboard on it (C), to paste onto others (V).
app-tags-copied = { $count } tag disalin
app-tags-copy-none = { $name } tidak punya tag untuk disalin
# Pasting (V) with nothing copied, or with copied text that isn't a list of tags.
app-tags-paste-none = Belum ada tag yang disalin. Tekan C pada aset untuk menyalin tagnya.
# Pasting tags that every one of the assets already has.
app-tags-paste-had = { $count } aset sudah punya tag itu
# After pasting: $count tags were added to $assets assets.
app-tags-pasted = { $count } tag ditambahkan ke { $assets } aset
app-bulk-untagged = { $tag } dilepas dari { $count } aset
app-bulk-tagged = { $count } aset diberi tag { $tag }
app-bulk-review = Tandai ditinjau
app-bulk-review-title = Tandai aset terpilih sebagai sudah ditinjau: aturan dan AI tidak akan mengubah tag-nya lagi
app-bulk-unreview = Tandai belum ditinjau
app-bulk-unreview-title = Hapus tanda ditinjau dari aset terpilih
app-bulk-reviewed =
    { $count ->
        [one] { $count } aset ditandai sudah ditinjau
       *[other] { $count } aset ditandai sudah ditinjau
    }
app-bulk-unreviewed =
    { $count ->
        [one] Tanda ditinjau dihapus dari { $count } aset
       *[other] Tanda ditinjau dihapus dari { $count } aset
    }
app-bulk-accept = Pertahankan tag tebakan
app-bulk-accept-title = Pertahankan semua tag yang dipasang aturan dan AI pada aset terpilih sebagai tag Anda sendiri
app-bulk-accepted =
    { $count ->
        [one] Tag tebakan dipertahankan pada { $count } aset
       *[other] Tag tebakan dipertahankan pada { $count } aset
    }
app-credits-failed = Tidak dapat membuat kredit: { $error }
app-archived-assets = { $count } aset diarsipkan
app-archived-one = { $name } diarsipkan
app-open-failed = Tidak dapat membuka aset itu: { $error }
app-unnamed-pack = paket
app-unnamed-collection = koleksi
app-unnamed-unit = entitas
app-unnamed-asset = aset
app-home-version = Hoard { $version } — kembali ke pustaka
app-home = Kembali ke pustaka
app-search-label = Cari aset
app-search-placeholder = Cari nama, path, tag
# The search box's tooltip: what can be typed in it besides words. Keep the examples (rock, stone, moss, "dry moss") in
# the language, and keep the `or`, the minus and the quotes as they are: the search reads those.
app-search-syntax-title = batu karang or batu: salah satu · -lumut: abaikan · "lumut kering": kata-kata ini bersama · pack:hutan: di nama paket
app-alt-leave-out = Alt-klik untuk mengabaikannya
app-views = Tampilan
app-library = Pustaka
app-packs = Paket
app-packs-working = { $count } sedang diproses
app-update-title = Hoard { $version } sudah rilis (server ini menjalankan { $current }). Tarik image atau biner baru lalu mulai ulang; basis data memperbarui dirinya sendiri.
app-update = Perbarui
app-theme = Tema
app-sign-in = Masuk
app-archive-title = Arsip: { $contents }
app-archive = Arsip
app-settings = Pengaturan
app-palette-title = Palet perintah ({ $keys })
app-import-folder = Impor folder
app-add-files = Tambah berkas
app-add-files-short = Tambah
app-add-more = Cara lain untuk menambahkan
app-more = Lainnya
app-split-label = Cara mengimpor folder ini
app-split-before = { "" }
app-split-after = { " " }berisi { $count } folder atau arsip.
app-split-each = Impor masing-masing sebagai paket tersendiri ({ $count })
app-split-one = Impor sebagai satu paket
app-cancel = Batal
app-filters = Filter
app-done = Selesai
app-yours = Milik Anda
app-favorites = Favorit
app-needs-review = Perlu ditinjau
app-needs-review-title = Hanya aset yang belum pernah ditinjau siapa pun (berlaku bersama filter lain)
# A filter in the Filters column: only assets with at least as many stars as the one picked beside it.
app-rated = Diberi peringkat
# Each of the five stars beside Rated, and what picking it keeps.
app-rated-min =
    { $count ->
       *[other] { $count } bintang ke atas
    }
# The star picked now, which picked again shows assets of any rating.
app-rated-any = Klik lagi untuk menampilkan semua peringkat
app-forget-search-label = Lupakan pencarian tersimpan { $name }
app-forget-search = Lupakan pencarian ini
# Beside each saved search in Filters: a house mark that makes it what the library opens to (only one is), and renaming it.
app-default-search-title = Buka pustaka dengan pencarian ini
app-default-search-on-title = Pustaka dibuka dengan pencarian ini. Klik untuk menghentikan.
app-default-search-label = Buka pustaka dengan { $name }
app-rename-search = Ganti nama
app-rename-search-label = Nama baru untuk { $name }
app-projects-title = Proyek yang menjalankan hoard sync dari sini, beserta isi sinkronisasi terakhirnya
app-projects = Proyek
app-project-synced = Disinkronkan { $when }
app-project-synced-by = Disinkronkan { $when } oleh { $who }
app-collections = Koleksi
app-units = Entitas
app-units-title = Karakter dan properti, masing-masing dengan aset yang menyusunnya
app-no-filters = Tidak ada filter untuk pencarian ini.
app-kind = Jenis
app-facets-more = { $count } lagi
app-facets-fewer = lebih sedikit
app-searching = Mencari…
app-searching-live = Mencari
app-asset-count = { $count } aset
app-clear-all = Hapus semua
app-save-name-label = Nama untuk pencarian ini
app-save-name-placeholder = Beri nama
app-save = Simpan
app-save-search-title = Simpan pencarian ini di Filter, di bawah Milik Anda
app-save-search = Simpan pencarian
# Beside Save search, after a saved search was chosen and then changed: keep the changes in that saved search instead.
# Save search then reads "Save as new".
app-update-search = Perbarui “{ $name }”
app-update-search-title = Simpan pilihan saat ini ke pencarian tersimpan ini
app-save-search-new = Simpan sebagai baru
app-select-title = Pilih beberapa aset untuk diberi tag, dikategorikan, dikoleksi, diunduh, atau diarsipkan bersama (X, atau Ctrl-klik)
app-select = Pilih
app-explore-title = Jelajahi model-model ini dalam 3D
app-fronts-title = Tampilkan model dari depan untuk menemukan yang menghadap ke arah yang salah
app-tile-size = Ukuran ubin
app-supporting-title = Buffer glTF, pustaka material, map dari material, material yang hanya dipakai satu model, dan berkas toko yang menjelaskan model. Semuanya ikut terunduh saat Anda mengunduh yang memakainya. Halaman lembar sprite, dan sprite-nya yang juga ada di paket sebagai gambar terpisah, ditampilkan bersama lembarnya. Aset yang ada di paket dalam beberapa format ditampilkan sekali, dalam format yang paling baik dibaca Hoard.
app-supporting-hidden = { $count } berkas pendukung disembunyikan
app-takes-stacked = Klip lain yang ditumpuk pada berkasnya: { $count }
app-takes-title = Berkas berisi banyak klip animasi ditampilkan sebagai satu ubin yang menyebut jumlahnya. Tampilkan mendaftar setiap klip sendiri-sendiri; mencari nama klip tetap menemukannya.
app-supporting-show = Tampilkan
app-supporting-shown = Termasuk berkas pendukung
app-supporting-hide = Sembunyikan
app-folders = Folder
app-folders-title = Lihat paket seperti di disk, satu folder demi satu folder
app-folders-label = Folder paket
app-welcome-title = Jatuhkan paket aset di mana saja di halaman ini
app-welcome-before = Zip, tarball, folder, atau berkas lepas, semuanya bisa. Hoard membongkarnya, menyimpan setiap berkas sekali berdasarkan hash-nya, membaca ukuran, durasi, dan jumlah poligon, lalu memberi tag pada semuanya agar Anda dapat mencari hal seperti{ " " }
app-welcome-example-1 = grass footsteps
app-welcome-example-2 = pbr stone
app-welcome-or = { " " }atau{ " " }
app-welcome-after = .
app-welcome-import-folder = Impor folder
app-welcome-choose-files = Pilih berkas
app-none-similar = Belum ada yang cukup mirip dengan { $name }.
app-none = Tidak ada yang cocok.
app-none-query = Tidak ada yang cocok dengan “{ $query }”.
app-none-imitation = Belum ada suara terukur yang mirip “{ $word }”.
app-none-heard = Belum ada suara terukur yang mirip bunyimu.
app-none-filters = Tidak ada yang cocok dengan filter ini.
app-none-query-filters = Tidak ada yang cocok dengan “{ $query }” dengan filter ini.
app-clear-search-filters = Hapus pencarian dan filter
app-loading-more = Memuat lebih banyak
app-keys-hint = Tombol panah untuk berpindah, Enter untuk membuka, Spasi untuk memutar suara, X atau Ctrl-klik untuk memilih beberapa (tekan lama di layar sentuh).
app-resize-label = Ubah ukuran panel detail
app-resize-title = Seret untuk mengubah ukuran · klik dua kali untuk lebar yang pas
app-selected-label = Aset terpilih
app-selected = { $count } dipilih
# The button on the bar of picked assets that opens the editor for all of them at once.
app-edit-selected = Edit…
app-edit-selected-title = Ubah tag dan kolom semuanya (E)
# Every match of the search is picked, including those not loaded yet.
app-selected-all =
    { $count ->
       *[other] { $count } hasil dipilih
    }
app-pick-assets = Pilih aset
app-download-zip = Unduh zip
app-credits-title = CREDITS.md untuk paket asal aset ini: siapa pembuatnya, lisensinya, dan baris kredit yang diminta
app-credits = Kredit
app-prefer-sources-title = SoundWave dan tekstur Unreal yang berkas aslinya berhasil dipulihkan Hoard
app-prefer-sources = WAV/PNG yang dipulihkan, bukan .uasset ({ $count })
bag-clear = Kosongkan pilihan
bag-glb-heading = Model sebagai GLB
bag-glb-text = Setiap model sebagai file .glb yang berdiri dengan Y ke atas dan menghadap ke depan, teksturnya sebagai file terpisah dalam folder textures yang dipakai bersama oleh model-model itu. Selebihnya masuk apa adanya.
bag-glb-download = Unduh zip GLB
bag-plain-heading = File apa adanya
bag-plain-text = Setiap file seperti saat diimpor, dengan yang dibutuhkannya, dalam folder untuk tiap paket.
bag-remove = Keluarkan { $name } dari pilihan
bag-more = dan { $count } lagi
app-bulk-tag-label = Tag untuk ditambahkan ke, atau dilepas dari, aset terpilih
app-bulk-tag-placeholder = Tag
app-bulk-tag-add-title = Tambahkan tag ini ke setiap aset terpilih
app-bulk-tag-add = Tambah
app-bulk-tag-remove-title = Lepas tag ini dari setiap aset terpilih
app-bulk-tag-remove = Lepas
app-remove-from-collection = Keluarkan dari { $name }
app-make-song = Kelompokkan sebagai lagu
app-make-song-title = Satu lagu dari suara-suara ini, masing-masing menjadi bagiannya; pilih juga sebuah lagu dan sisanya masuk ke dalamnya
app-make-unit = Buat entitas dari pilihan
app-make-unit-title = Entitas dinamai menurut model pertama yang dipilih, yang menjadi aset utamanya; sisanya masuk menurut jenisnya
app-remove-from-unit = Keluarkan dari { $name }
app-unfavorite = Hapus dari favorit
app-favorite = Favoritkan
app-select-all = Pilih semua { $count }
# Picks every match of the search, including those not loaded yet, to edit them all.
app-select-matching =
    { $count ->
       *[other] Pilih semua { $count } hasil
    }
# The dialog that edits many picked assets at once (E). Its heading.
bulk-edit-title =
    { $count ->
       *[other] Edit { $count } aset
    }
# Its heading when editing every match of a search.
bulk-edit-title-all =
    { $count ->
       *[other] Edit semua { $count } hasil
    }
bulk-edit-close = Tutup
bulk-edit-tags = Tag
bulk-edit-tag-add = Tambah tag ke semuanya
# Beside a tag: how many of the assets being edited have it, e.g. "3 of 12".
bulk-edit-tag-count = { $have } dari { $count }
bulk-edit-untick = Hapus semua centang
bulk-edit-untick-title = Lepas semua tag, lalu centang yang ingin dipertahankan
# Editing every match of a search: the tags listed are only the most used among them.
bulk-edit-tags-most-used = Tag yang paling sering dipakai di antaranya
# In a field whose value differs between the assets: each keeps its own unless something is typed.
bulk-edit-mixed = Beragam, dibiarkan apa adanya
# In a field when editing every match of a search: each keeps its own unless something is typed.
bulk-edit-keep = Dibiarkan apa adanya
# In a field that was emptied: saving clears it on all of them.
bulk-edit-cleared = Dikosongkan di semuanya
bulk-edit-reset = Kembalikan seperti semula
bulk-edit-all-note = Ini mengubah semua hasil, termasuk yang belum dimuat, dan tidak bisa dibatalkan dalam satu langkah.
bulk-edit-save =
    { $count ->
       *[other] Simpan { $count } perubahan
    }
bulk-edit-nothing = Tidak ada yang berubah
bulk-edit-saved =
    { $count ->
       *[other] { $count } aset diperbarui
    }
app-archive-selected-title = Keluar dari pencarian sampai dipulihkan atau dihapus permanen, dari Arsip
app-drop-items = Jatuhkan { $count } item untuk menambahkannya
app-drop = Jatuhkan untuk menambahkan ke Hoard
app-drop-hint = Setiap berkas atau folder tingkat atas menjadi paket tersendiri. Ukuran gigabyte tidak masalah; berkas besar dilanjutkan jika koneksi terputus.

## Palet perintah (CommandPalette.vue, dengan perintahnya dari App.vue)

palette-group-go-to = Buka
palette-group-actions = Tindakan
palette-group-theme = Tema
palette-group-news = Yang baru
palette-news-show = Tampilkan yang baru
palette-news-mark-all = Tandai semua yang baru sebagai sudah dilihat
palette-news-keywords = baru berita perubahan fitur rilis dilihat new news changes features release seen
palette-group-kinds = Jenis
palette-group-packs = Paket
palette-group-collections = Koleksi
palette-group-units = Entitas
palette-group-projects = Proyek
palette-group-saved = Pencarian tersimpan
palette-group-assets = Aset
palette-hint-current = saat ini
palette-library = Pustaka
palette-library-keywords = aset kisi beranda assets grid home
palette-favorites = Favorit
palette-favorites-keywords = bintang disukai starred stars liked
palette-packs = Paket
palette-archive = Arsip
palette-archive-keywords = sampah tempat sampah dihapus pulihkan trash recycle bin deleted restore
palette-stats = Statistik pustaka
palette-stats-keywords = statistik angka ukuran ruang disk jumlah statistics numbers size disk space count
palette-copies = Salinan hampir sama
palette-copies-keywords = duplikat sama mirip diubah-ukuran dikonversi ruang terbuang duplicates same similar resized converted wasted space dedupe
palette-search = Cari
palette-add-files = Tambah berkas…
palette-add-files-keywords = unggah impor upload import
palette-import-folder = Impor folder…
palette-import-folder-keywords = unggah paket upload pack
palette-select-all = Pilih semua { $count } yang ditampilkan
palette-select-all-keywords = centang check
palette-select-several = Pilih beberapa…
palette-select-several-keywords = massal banyak tag arsip bulk multiple archive
palette-archive-selected = Arsipkan { $count } yang dipilih
palette-archive-selected-keywords = hapus buang sampah delete remove trash
palette-edit-selected = Edit { $count } yang dipilih
# Words that find the action above when typed into the command palette.
palette-edit-selected-keywords = ubah massal tag kategori lisensi rating
palette-paste-tags = Tempel tag yang disalin ke { $count } aset terpilih
palette-clear-selection = Kosongkan pilihan
palette-clear-filters = Hapus filter
palette-clear-filters-keywords = setel ulang reset
palette-hide-supporting = Sembunyikan berkas pendukung
palette-show-supporting = Tampilkan berkas pendukung
palette-supporting-keywords = normal map roughness mask normal maps roughness masks
palette-account = Akun dan token akses
palette-account-keywords = kata sandi masuk pengguna token api password login user
palette-sign-out = Keluar ({ $name })
palette-sign-out-keywords = keluar log out logout
palette-sign-in = Masuk
palette-sign-in-keywords = masuk akun kata sandi log in login account password
palette-settings = Pengaturan
palette-settings-keywords = blender ffmpeg llm ai penandaan tag unreal admin alat preferensi tagging tools preferences
palette-shortcuts = Pintasan keyboard
palette-shortcuts-keywords = bantuan tombol help keys
palette-theme-keywords = tema tampilan mode theme appearance
palette-theme-variant-keywords = tampilan warna appearance color
palette-light-theme = Tema terang: { $name }
palette-dark-theme = Tema gelap: { $name }
palette-kind-all = Semua jenis (berhenti menampilkan hanya { $kind })
palette-kind-only = Hanya { $kind }
palette-title = Palet perintah
palette-placeholder = Cari aset, buka paket, jalankan perintah…
palette-results = Hasil
palette-searching = Mencari…
palette-no-match = Tidak ada yang cocok dengan “{ $query }”
palette-foot-move = pindah
palette-foot-run = jalankan
palette-foot-shortcuts = semua pintasan

## Pintasan keyboard (ShortcutsDialog.vue)

shortcuts-title = Pintasan keyboard
shortcuts-close = Tutup
shortcuts-anywhere = Di mana saja
shortcuts-palette = Palet perintah: cari, lompat, jalankan
shortcuts-search = Cari
shortcuts-this-list = Daftar ini
shortcuts-escape = Tutup, kosongkan pilihan, atau tutup detail
shortcuts-library = Pustaka
shortcuts-move = Berpindah antarubin (atau J dan K)
shortcuts-open = Buka detail
shortcuts-play-sound = Putar atau hentikan suara
shortcuts-select = Pilih atau batalkan pilihan
shortcuts-favorite = Tambahkan ke atau keluarkan dari favorit Anda
shortcuts-reviewed = Tandai sudah ditinjau, atau tidak
shortcuts-tag = Tambah tag
shortcuts-edit = Edit yang dipilih
shortcuts-copy-tags = Salin tagnya
shortcuts-paste-tags = Tempel tag yang disalin ke yang dipilih
shortcuts-key-click = klik
shortcuts-select-range = Pilih rentang
shortcuts-select-all = Pilih semua yang ditampilkan
shortcuts-sound-player = Pemutar suara
shortcuts-play-pause = Putar atau jeda
shortcuts-skip = Mundur atau maju
shortcuts-start-end = Awal atau akhir
shortcuts-image-inspector = Pemeriksa gambar
shortcuts-zoom = Perbesar atau perkecil
shortcuts-fit = Sesuaikan dengan jendela
shortcuts-actual-pixels = Piksel sebenarnya
shortcuts-tile = Ubin 3×3 untuk memeriksa sambungan
shortcuts-background = Latar berikutnya
shortcuts-channel = Tampilkan satu kanal

## KindChips.vue

kinds-group = Jenis aset

## TagChip.vue

tag-title-with-source = { $tag } ({ $source })
tag-source-human = ditambahkan oleh orang
tag-source-rule = dari pemberi tag offline
tag-source-meta = diukur dari berkas
tag-source-ai = disarankan oleh AI
tag-remove = Hapus tag { $tag }
tag-accept = Pertahankan tag { $tag }
tag-accept-title = Pertahankan tebakan ini sebagai tag Anda sendiri
tag-reject-title = Lepas; pemberi tag tidak akan memasangnya lagi
# In the list offered while typing a tag: before a tag nobody has used yet, which adding will create.
tag-suggest-new = Tag baru
# Heading over tags in use that look like the new one typed (a plural, another spelling, a typo).
tag-suggest-near = Maksud Anda
# After a tag offered because what was typed is an old name that was merged into it.
tag-suggest-alias = dulu { $alias }

## ActivityIndicator.vue

activity-label-idle = Aktivitas latar belakang: diam
activity-label-running = Aktivitas latar belakang: { $running } berjalan
activity-label-queued = Aktivitas latar belakang: { $running } berjalan, { $queued } dalam antrean
activity-title = Aktivitas latar belakang
activity-unreachable = Tidak dapat menghubungi server
activity-unreachable-desktop = Hoard tidak merespons
activity-empty = Tidak ada yang berjalan. Impor, pemberian tag, konversi, dan unduhan zip muncul di sini selagi diproses.
activity-queued = dalam antrean
activity-stop = Hentikan “{ $what }”
activity-stop-tagging = Hentikan semua penandaan AI ({ $count })
activity-seconds = { $s } dtk
activity-minutes = { $min } mnt
activity-hours = { $h } j { $min } mnt
activity-percent = { $pct }%

## AssetTile.vue

tile-triangles = { $count } segitiga
tile-takes = { $count } klip
tile-label = { $name }, { $category }
tile-label-detail = { $name }, { $category }, { $detail }
tile-parts = { $count } bagian
tile-play = Putar { $name }
tile-pause = Jeda { $name }
tile-favorite = Favoritkan { $name }
tile-in-favorites = Ada di favorit Anda
tile-add-favorite = Tambahkan ke favorit Anda (F)
tile-more-like = Lainnya yang mirip { $name }
tile-more-like-this = Lainnya yang mirip ini
tile-select = Pilih { $name }

## CollectionPicker.vue

collections-add = Tambahkan ke koleksi
collections-menu = Koleksi
collections-find-label = Cari atau buat koleksi
collections-find-placeholder = Cari atau beri nama koleksi baru
collections-create = Buat
collections-empty = Belum ada koleksi. Ketik nama untuk memulai.
units-add = Tambahkan ke entitas
units-menu = Entitas
units-role-label = Sebagai
units-skin-label = Skin atau varian yang mana
units-skin-placeholder = Label (merah, musim dingin…)
units-find-label = Cari atau beri nama entitas
units-find-placeholder = Cari atau beri nama entitas baru
units-create = Buat
units-empty = Belum ada entitas. Ketik nama untuk memulai.
unit-role-main = Utama
unit-role-look = Tampilan
unit-role-rig = Rig
unit-role-animation = Animasi
unit-role-part = Bagian
unit-role-skin = Skin
unit-role-variant = Varian
unit-role-sound = Suara
unit-role-extra = Ekstra
unit-load-failed = Tidak dapat memuat entitas: { $error }
unit-change-failed = Tidak dapat mengubah entitas: { $error }
unit-member-removed = { $asset } dikeluarkan dari { $name }
unit-member-remove = Keluarkan { $asset } dari { $name }
unit-member-archived = Di arsip: tidak muncul di pencarian sampai dipulihkan
unit-rename-label = Nama entitas
unit-rename = Ganti nama
unit-delete = Hapus entitas
unit-delete-title = Hapus entitas { $name }?
unit-delete-body =
    { $count ->
       *[other] { $count } asetnya tetap ada di pustaka.
    }
unit-deleted = Entitas { $name } dihapus
unit-count =
    { $count ->
       *[other] { $count } aset
    }
unit-empty = Belum ada apa pun di entitas ini. Tambahkan aset dari detailnya, masing-masing dengan perannya.

## FolderPicker.vue

folders-list = Folder
folders-close = Tutup
folders-browse = Telusuri…
folders-up-title = Naik satu folder
folders-up = Naik
folders-this-computer = Komputer ini
folders-none = Tidak ada folder di sini.

## LocationForm.vue

locations-mode-question = Apa yang harus dilakukan Hoard dengan folder ini?
locations-mode-managed = Klaim: Hoard menyimpan paket saya di sini
locations-mode-managed-hint = Paket yang Anda unggah atau impor disalin ke sini, dan Hoard menjaganya tetap rapi. Folder ini sekarang milik Hoard, jadi jangan ubah isinya.
locations-mode-watched = Pantau: paket saya sudah ada di sini
locations-mode-watched-hint = Setiap folder di dalamnya menjadi paket. Hoard membaca berkas di tempatnya dan tidak pernah mengubah, memindahkan, atau menghapusnya, serta mengambil folder baru saat muncul.
locations-folder-desktop = Folder
locations-folder-placeholder = Folder tempat paket Anda berada
locations-folder-hint-managed = Hoard membuatnya jika belum ada. Di Docker, ini adalah folder yang sudah Anda pasang ke dalam container.
locations-folder-hint-managed-desktop = Hoard membuatnya jika belum ada.
locations-folder-hint-watched = Di Docker, pasang dulu folder ke dalam container (hanya-baca tidak masalah), lalu pilih di sini.
locations-folder-hint-watched-desktop = Hoard hanya membacanya: tidak ada isinya yang diubah.
locations-name = Nama
locations-name-placeholder-managed = Pustaka
locations-name-placeholder-watched = Paket saya
locations-files = Berkas yang disimpan di sini
locations-catch-all = Juga semua yang tidak diterima lokasi lain
locations-kinds-hint = Berkas paket baru disimpan di lokasi yang mencentang jenisnya. Sisanya ke lokasi penampung.
locations-files-all = Semuanya, untuk saat ini. Tambahkan lokasi lain nanti dari Pengaturan untuk mengirim jenis tertentu (misalnya musik) ke disk lain.
locations-first-watched-note = Mengunggah memerlukan pustaka yang disimpan Hoard. Anda dapat menambahkannya nanti dari Pengaturan → Lokasi pustaka.
locations-checking = Memeriksa folder…
locations-add = Tambah lokasi
locations-cancel = Batal

## LocationsPanel.vue

locations-failed = { $what }: { $error }
locations-load-failed = Tidak dapat memuat lokasi pustaka
locations-takes-and-rest = { $kinds }, dan semua yang lain
locations-takes-rest = Semua yang tidak diterima lokasi lain
locations-takes-everything = Semuanya
locations-takes-nothing = Belum ada
locations-save-failed = Tidak dapat menyimpan lokasi
locations-unwatch-title = Berhenti memantau { $name }?
locations-unwatch-body = { $count } paketnya keluar dari Hoard, beserta tag dan catatannya. Berkas di folder tidak disentuh.
locations-unwatch-body-empty = Berkas di folder tidak disentuh.
locations-unwatch = Berhenti memantau
locations-remove-title = Hapus { $name }?
locations-remove-body = Semua berkas di dalamnya dipindahkan dulu ke lokasi lain, sesuai jenisnya; lokasi ini dihapus setelah kosong. Tidak ada yang hilang.
locations-remove-body-only = Jika lokasi ini berisi berkas, tambahkan dulu lokasi lain sebagai tujuan pemindahan.
locations-remove = Hapus
locations-removed = { $name } dihapus
locations-emptying = Memindahkan berkas keluar dari { $name }; lokasi ini dihapus setelah selesai
locations-offline-title = { $name } tidak dapat dijangkau
locations-offline-body = Berkasnya tidak dapat dipindahkan selagi lokasi ini offline. Tetap hapus? Berkas yang masih ada di sana akan tampil sebagai hilang.
locations-remove-anyway = Tetap hapus
locations-remove-failed = Tidak dapat menghapus { $name }
locations-rebalancing = Memindahkan berkas tersimpan ke lokasi yang menerima jenisnya
locations-rebalance-failed = Tidak dapat memindahkan berkas
locations-scanned-never = belum dipindai
locations-scanned-now = baru saja dipindai
locations-scanned-minutes = dipindai { $mins } mnt yang lalu
locations-scanned-hours = dipindai { $hours } j yang lalu
locations-scanned-date = dipindai { $date }
locations-scan-failed = Tidak dapat memindai { $name }
locations-watching = Memantau { $name }
locations-added = { $name } ditambahkan
locations-loading = Memuat…
locations-managed-title = Pustaka yang disimpan Hoard
locations-watched-title = Folder pantauan
locations-managed-hint = Unggahan dan impor disalin ke sini. Setiap lokasi menerima jenis yang dicentangnya; lokasi penampung menerima sisanya.
locations-watched-hint = Folder berisi paket yang diindeks di tempatnya. Hoard tidak pernah mengubah berkas di dalamnya, dan mencari folder baru serta yang dihapus setiap 15 menit.
locations-managed-empty = Belum ada, jadi unggahan tidak punya tempat. Tambahkan di bawah.
locations-reachable = Dapat dijangkau
locations-unreachable-now = Tidak dapat dijangkau saat ini
locations-catch-all-tag = penampung
locations-packs = { $count } paket
locations-unreachable = tidak dapat dijangkau
locations-scanning = Memindai…
locations-scan = Pindai sekarang
locations-edit = Edit
locations-catch-all-locked = Untuk mengubah ini, jadikan lokasi lain sebagai lokasi penampung
locations-edit-hint-before = Berlaku untuk berkas yang ditambahkan mulai sekarang. Untuk memindahkan yang sudah tersimpan, gunakan
locations-edit-hint-after = di bawah.
locations-save = Simpan
locations-rebalance = Pindahkan berkas tersimpan agar sesuai
locations-rebalance-hint = Setelah mengubah apa yang diterima lokasi: berkas yang sudah tersimpan dipindahkan ke lokasi tujuan jenisnya saat ini.
locations-add-title = Tambahkan lokasi
locations-add-hint = Disk lain untuk jenis berkas tertentu, atau folder berisi paket yang sudah Anda punya.
locations-kind-question = Lokasi jenis apa ini?
locations-kind-folder = Sebuah folder
locations-kind-folder-hint = Di disk atau share NAS yang dipasang ke dalam container, atau folder yang disinkronkan oleh Dropbox, Google Drive, OneDrive, atau iCloud Drive. Hoard bisa menyimpan file di sana, atau memantau paket yang sudah Anda miliki.
locations-kind-folder-hint-desktop = Di komputer ini, disk lain atau share NAS, atau folder yang disinkronkan oleh Dropbox, Google Drive, OneDrive, atau iCloud Drive. Hoard bisa menyimpan file di sana, atau memantau paket yang sudah Anda miliki.
locations-kind-s3-hint = Bucket di Amazon S3 atau layanan serupa: Backblaze B2, Cloudflare R2, Wasabi, MinIO, Garage. Hoard menyimpan file di sana.
locations-s3-title = Penyimpanan S3
locations-s3-hint = Lokasi s3://bucket-name adalah bucket di layanan ini: AWS, atau layanan apa pun yang kompatibel dengan S3 (Backblaze B2, Cloudflare R2, Wasabi, MinIO, Garage di NAS).
locations-bucket = Bucket
locations-bucket-hint = Nama bucket yang sudah ada. Kunci di atas harus bisa mencantumkan, membaca, dan menulis ke bucket itu.
locations-s3-endpoint = Alamat
locations-s3-endpoint-placeholder = Kosongkan untuk AWS; mis. https://s3.eu-central-003.backblazeb2.com
locations-s3-region = Wilayah
locations-s3-access-key = ID kunci akses
locations-s3-secret-key = Kunci akses rahasia
locations-s3-headers = Header tambahan
locations-s3-headers-placeholder = Name=value, satu per baris (misalnya untuk Cloudflare Access)
locations-s3-kept = Tersimpan (ketik untuk mengganti)
locations-s3-secrets = Kunci dan header disimpan bersama pengaturan server, dan tidak pernah ditampilkan lagi.
locations-s3-secrets-desktop = Kunci dan header disimpan di keychain komputer ini, dan tidak pernah ditampilkan lagi.
locations-s3-saved = Pengaturan penyimpanan S3 tersimpan
locations-s3-save-failed = Tidak dapat menyimpan pengaturan penyimpanan S3
locations-add-more = Tambahkan lokasi…

## IssuesPanel.vue

issues-failed = { $what }: { $error }
issues-load-failed = Tidak dapat memuat Masalah
issues-started =
    { $count ->
        [1] Dimulai lagi.
       *[other] { $count } hal dimulai lagi.
    }
issues-retry-failed = Tidak dapat mencoba lagi
issues-dismiss-failed = Tidak dapat mengabaikan
issues-dismiss-all-title = Abaikan semua { $count }?
issues-dismiss-all-body = “{ $title }” dikosongkan. Apa pun yang gagal lagi akan tercantum lagi.
issues-dismiss-all = Abaikan semua
issues-just-now = baru saja
issues-minutes-ago = { $mins } mnt yang lalu
issues-hours-ago = { $hours } j yang lalu
issues-loading = Memuat…
issues-none = Tidak ada yang salah.
issues-action-all = { $action } semua
issues-open-asset = Buka
issues-open-pack = Tampilkan paket
issues-open-locations = Lokasi pustaka
issues-where-before = di
issues-where-after = { "" }
issues-times = { $count } kali
issues-starting = Memulai…
issues-dismiss-named = Abaikan { $title }
issues-dismiss = Abaikan
issues-show-fewer = Tampilkan lebih sedikit
issues-show-all = Tampilkan semua { $count }
issues-not-listed = { $count } lainnya tidak tercantum.

## archive.ts

archive-anyway = Tetap arsipkan
archive-failed = Tidak dapat mengarsipkan: { $error }
archive-undo = Urungkan
archive-restore-failed = Tidak dapat memulihkan: { $error }
archive-count-packs-and-assets = { $packs } paket dan { $assets } aset
archive-count-packs = { $packs } paket
archive-count-assets = { $assets } aset
archive-count-nothing = tidak ada

## ArchiveView.vue

archive-load-failed = Tidak dapat memuat arsip: { $error }
archive-warning-with-uses = { $uses } { $body }
archive-restored = { $what } dipulihkan
archive-purged = { $what } dihapus permanen
archive-purge-failed = Tidak dapat menghapus: { $error }
archive-purge-title = Hapus { $name } secara permanen?
archive-purge-pack-body = { $count } asetnya dan { $size } berkas juga ikut terhapus, kecuali berkas yang dipakai bersama paket lain. Tindakan ini tidak dapat diurungkan.
archive-purge = Hapus permanen
archive-purge-asset-body = Berkasnya dibebaskan kecuali dipakai bersama aset lain. Tindakan ini tidak dapat diurungkan.
archive-empty-title = Kosongkan arsip?
archive-empty-body = { $what } akan dihapus permanen, dan berkasnya dibebaskan. Tindakan ini tidak dapat diurungkan.
archive-empty = Kosongkan arsip
archive-title = Arsip
archive-intro = Paket dan aset yang diarsipkan tidak muncul di pencarian, jumlah, dan daftar tag. Pulihkan, atau hapus permanen untuk membebaskan ruangnya.
archive-loading = Memuat…
archive-is-empty = Arsip kosong
archive-is-empty-hint = Arsipkan paket atau aset, dan itu akan menunggu di sini sampai Anda memulihkan atau menghapusnya secara permanen.
archive-packs = Paket
archive-assets = Aset
archive-asset-count = { $count } aset
archive-archived = diarsipkan { $when }
archive-from = dari { $pack }
archive-restore = Pulihkan
archive-show-more = Tampilkan lebih banyak ({ $count } tersisa)

## mine.ts

projects-favorite-add-failed = Tidak dapat menambahkan ke favorit Anda: { $error }
projects-favorite-remove-failed = Tidak dapat mengeluarkan dari favorit Anda: { $error }
projects-save-search-failed = Tidak dapat menyimpan pencarian: { $error }
projects-forget-search-failed = Tidak dapat menghapus { $name }: { $error }
projects-change-search-failed = Tidak dapat mengubah { $name }: { $error }

## projects.ts

projects-list-and = { $items } dan { $last }
projects-list-separator = ,{ " " }
projects-use = { $name } ({ $files })
projects-use-more = { $count } lainnya
projects-other = { $count } proyek lain
projects-usage-title-one = { $name } memakai ini
projects-usage-title = { $count } proyek memakai ini
projects-usage-body-one = Dipakai di { $list }: hoard sync berikutnya akan mengeluarkannya.
projects-usage-body = Dipakai di { $list }: hoard sync berikutnya di masing-masing proyek akan mengeluarkannya.

## uploader.ts

upload-network-error = galat jaringan
upload-no-reply = tidak ada balasan selama { $seconds } dtk
upload-retrying = Mencoba lagi { $what } ({ $attempt } dari { $attempts }): { $error }
upload-gave-up = { $what }: { $error } setelah { $attempts } percobaan
upload-failed-plain = gagal
upload-already-imported = sudah diimpor
upload-part-failed = unggahan gagal ({ $status })
upload-batch = kelompok berisi { $count } berkas
upload-batch-failed = kelompok gagal ({ $status })
upload-finish = selesaikan unggahan

## UploadQueue.vue

upload-eta-seconds = { $s } dtk lagi
upload-eta-minutes = { $min } mnt lagi
upload-eta-hours = { $h } j lagi
upload-queue = Impor
upload-importing = Mengimpor { $count } paket
upload-bytes-of = { $sent } dari { $total }
upload-rate = { $size }/dtk
upload-waiting = Menunggu
upload-unpacking = Sudah diunggah, sekarang dibongkar
upload-already = Sudah ada di pustaka
upload-stopped = Dihentikan
upload-files-of = { $done } dari { $total } berkas
upload-resumed = dilanjutkan, { $size } sudah ada
upload-skipped = Berkas yang persis sama sudah diimpor sebagai “{ $name }”, jadi dilewati.
upload-error = { $error }. Kemajuan Anda tersimpan: coba lagi, atau jatuhkan lagi berkas yang sama nanti.
upload-retry = Coba lagi
# $name is the pack the library has already that these files go into.
upload-update = Perbarui “{ $name }”
upload-copy = Impor sebagai salinan
# $name is the pack the library has already that the upload goes into.
upload-into = Masuk ke “{ $name }”, yang sudah ada di pustaka: berkas baru ditambahkan dan yang berubah diganti.
upload-own-pack = Jadikan paket tersendiri
upload-dismiss = Abaikan
upload-cancel = Batal
upload-minimize = Kecilkan
upload-expand = Tampilkan impor
upload-pill = Mengimpor { $count } · { $percent }%
upload-pill-stopped = Berhenti: { $count }
upload-interrupted = Terputus
upload-resume = Lanjutkan
upload-resume-all = Lanjutkan semua
upload-resume-hint-folder = Pilih folder yang sama lagi, atau jatuhkan ke halaman, untuk melanjutkan dari tempat berhentinya.
upload-resume-hint-file = Pilih file yang sama lagi, atau jatuhkan ke halaman, untuk melanjutkan dari tempat berhentinya.
upload-not-same = Itu bukan file yang sama, jadi tidak ada yang dilanjutkan.
upload-permission-denied = Peramban tidak diizinkan membaca file itu lagi. Pilih saja file-nya.

## PacksView.vue

packs-rename-failed = Tidak dapat mengganti nama: { $error }
packs-collection-deleted = Koleksi { $name } dihapus
packs-delete-failed = Tidak dapat menghapus: { $error }
packs-status-uploading = Mengunggah (berkas yang sudah diterima)
packs-status-ingesting = Membongkar dan memberi tag
packs-status-analyzing = LLM sedang memberi tag
packs-status-ready = Siap
packs-status-failed = Gagal
packs-retag-failed = Tidak dapat memulai pemberian tag ulang: { $error }
packs-read-files-failed = Tidak dapat membaca berkas paket: { $error }
packs-context-load-failed = Tidak dapat memuat detail toko paket: { $error }
packs-undo-store-failed = Tidak dapat melepas halaman toko: { $error }
packs-context-save-failed = Tidak dapat menyimpan detail toko: { $error }
packs-unreal-load-failed = Tidak dapat memuat status konversi Unreal: { $error }
packs-unreal-discard-title = Buang berkas aslinya?
packs-unreal-discard-body = Berkas .uasset asli di { $name } dibuang setelah dikonversi. Data khusus Unreal di dalamnya, seperti grafik material, hilang selamanya.
packs-unreal-discard-confirm = Konversi dan buang
packs-unreal-convert-failed = Tidak dapat memulai konversi: { $error }
packs-unreal-fact-converted = { $done } dikonversi dari Unreal
packs-unreal-fact-packages = { $left } paket Unreal
packs-unreal-fact-both = { $done } dikonversi dari Unreal, { $left } masih berupa paket
packs-thumbs-canceled = Dibatalkan setelah { $done } dari { $total }
packs-thumbs-drew = { $count } model digambar
packs-thumbs-result = { $lead }: { $improved } gambar mini diganti.
packs-thumbs-result-failed = { $lead }: { $improved } gambar mini diganti, { $failed } tidak dapat digambar.
packs-archived = { $name } dan { $count } asetnya diarsipkan
packs-blobs-bad = { $count } berkas gagal dalam pemeriksaan integritas terakhirnya.
packs-collections = Koleksi
packs-browse-named = Telusuri { $name }
packs-collection-name = Nama koleksi
packs-save = Simpan
packs-cancel = Batal
packs-assets = { $count } aset
packs-updated = Diperbarui { $date }
packs-collection-download = Unduh (.zip)
packs-collection-credits = Kredit
packs-collection-credits-title = Siapa pembuat paket asal aset ini, lisensinya, dan baris kredit yang diminta
packs-rename = Ganti nama
packs-delete = Hapus
packs-packs = Paket
packs-empty = Belum ada paket. Jatuhkan zip atau folder di mana saja di halaman ini untuk menambahkannya.
packs-find = Cari paket
packs-find-placeholder = Cari paket berdasarkan nama, toko, lisensi, atau tag
packs-sort = Urutan
packs-sort-new = Terbaru dulu
packs-sort-old = Terlama dulu
packs-sort-size = Terbesar dulu
packs-sort-assets = Aset terbanyak dulu
packs-sort-count = Jumlah aset
packs-sort-smallest = Terkecil dulu
packs-sort-fewest = Aset tersedikit dulu
packs-with-kind = Paket berisi
packs-kind-any = Jenis apa saja
packs-count = { $count } paket
packs-state = Status
packs-state-any = Status apa saja
packs-state-working = Sedang diproses
packs-state-failed = Gagal
packs-state-untagged = Belum dideskripsikan
packs-state-unlicensed = Tanpa lisensi tercatat
packs-store = Toko
packs-store-any = Toko apa saja
packs-store-from = Dari { $store }
packs-store-none = Tanpa halaman toko
packs-shown-of = { $shown } dari { $total }
packs-clear = Hapus
packs-no-match = Tidak ada paket yang cocok.
packs-clear-all = Hapus pencarian dan filter
packs-pack-name = Nama paket
packs-thumbs-drawing = Menggambar gambar mini di browser ini…
packs-thumbs-drawing-count = Menggambar gambar mini di browser ini: { $done } dari { $total }…
packs-thumbs-stopped = Dihentikan: { $error }
packs-thumbs-none = Setiap model di sini sudah memiliki gambar mini yang digambar dengan semua teksturnya.
packs-dismiss = Abaikan
packs-license = Lisensi: { $license }
packs-license-tier = Lisensi: { $license } ({ $tier })
packs-license-not-found = tidak ditemukan
packs-from-before = Dari
packs-from-after = { "" }
packs-added = Ditambahkan { $date }
pack-panel-label = Tentang paket ini
pack-panel-hide = Sembunyikan detail paket
pack-cover-previous = Gambar sebelumnya
pack-cover-next = Gambar berikutnya
pack-cover-picture = Gambar { $n } dari { $count }
pack-panel-kinds = Isinya
pack-panel-all = Semua paket
packs-download = Unduh paket (.zip)
packs-store-details = Detail toko
packs-more-named = Tindakan lain untuk { $name }
packs-more = Lainnya
# The small button on a pack's card that opens its details beside the cards. $name is the pack's name.
packs-about-named = Tentang { $name }
# A notice above the packs when background work stopped because the server's disk filled up.
packs-paused-disk = Impor dijeda: disk penuh
# The same notice when the server ran out of memory.
packs-paused-memory = Impor dijeda: memori server habis
packs-paused-cache = Impor dijeda: cache Hoard sudah mencapai batasnya
packs-paused-cache-what = Yang sedang menunggu tetap di antrean, dan mulai lagi dengan sendirinya begitu cache kembali di bawah batasnya. Jika ada pekerjaan yang berhenti di tengah jalan, naikkan batasnya di Pengaturan → Performa, atau kosongkan ruang, lalu lanjutkan.
packs-paused-what = Yang sedang menunggu tetap dalam antrean dan berlanjut dari titik terakhirnya. Kosongkan ruang, lalu lanjutkan.
packs-paused-resume = Lanjutkan
packs-rename-more = Ganti nama…
packs-retag-rules = Jalankan ulang pemberi tag offline
packs-retag-llm = Jalankan ulang pemberi tag LLM
packs-make-thumbs = Buat gambar mini di browser ini
packs-make-thumbs-title = Buka setiap model di penampil 3D tersembunyi, satu per satu, dan pakai gambarnya sebagai gambar mini jika lebih bagus daripada buatan server
packs-make-thumbs-title-desktop = Buka setiap model di penampil 3D tersembunyi, satu per satu, dan pakai gambarnya sebagai gambar mini jika lebih bagus daripada buatan Hoard
packs-read-files = Baca lagi berkas paket
packs-credits = Unduh kredit
packs-credits-title = CREDITS.md: siapa pembuat paket, lisensinya, dan baris kredit yang diminta
packs-unreal-open = Konversi konten Unreal…
packs-archive = Arsipkan paket
packs-unreal-intro = Hoard membaca sendiri paket Unreal dan menyimpan isinya sebagai berkas biasa: tekstur sebagai PNG atau EXR, suara sebagai WAV, material sebagai JSON. Berkas hasil konversi menggantikan paket Unreal itu, dengan tetap mempertahankan tag, tautan, dan koleksinya.
packs-unreal-converted =
    { $count ->
       *[other] dikonversi
    }
packs-unreal-converted-kept =
    { $count ->
       *[other] dikonversi, { $kept } dengan berkas asli tetap disimpan
    }
packs-unreal-pending =
    { $count ->
       *[other] belum diperiksa
    }
packs-unreal-needs-editor =
    { $count ->
       *[other] menunggu Unreal Editor
    }
packs-unreal-unsupported =
    { $count ->
       *[other] tanpa format umum
    }
packs-unreal-failed =
    { $count ->
       *[other] gagal
    }
packs-unreal-reasons = Mengapa paket tersisa
packs-unreal-editor-before = Mesh dan animasi memerlukan Unreal Editor. Di mesin yang terpasang Unreal, jalankan
packs-unreal-editor-command = hoard unreal-worker --editor <path ke UnrealEditor-Cmd>
packs-unreal-editor-after = ; perintah itu mengekspornya sebagai FBX dan mengunggah hasilnya ke sini.
packs-unreal-discard = Buang berkas .uasset asli setelah dikonversi
packs-unreal-discard-hint = Membebaskan ruang. Data khusus Unreal, seperti grafik material, hilang.
packs-unreal-drop = Hapus paket Unreal tanpa format umum
packs-unreal-drop-hint = Blueprint, level, dan aset lain yang khusus engine.
packs-unreal-convert = Konversi
packs-context-hint-before = Asal paket dan apa kata penjualnya tentang paket itu. Pemberi tag LLM membaca ini bersama setiap berkas, jadi uraian toko seperti "120 ice and fire spells" membantunya menamai
packs-context-hint-after = .
packs-store-auto = Ditemukan otomatis: paket itu sendiri menyebutkan halaman ini.
packs-store-not-this = Bukan yang ini
packs-lookup-label = Cari di toko
packs-lookup-placeholder = Nama paket di toko
packs-lookup-searching = Mencari…
packs-lookup-search = Cari di toko
packs-lookup-hide = Sembunyikan
packs-lookup-clues = Dari berkas paket: { $clues }.
packs-lookup-also = Juga mencari { $queries }.
packs-lookup-quoted = “{ $query }”
packs-lookup-nothing = Tidak ada yang mirip di Fab, itch.io, Kenney, atau OpenGameArt. Coba kata yang lebih sedikit atau berbeda.
packs-lookup-use = Pakai
# Clicking Use on a store match lays it out field by field: what Store details has now beside what the store says,
# each with a checkbox to take it or leave it.
packs-review-now = Sekarang
packs-review-store = Dari toko
packs-review-same = Sama
packs-review-read-page = Dibaca dari halaman saat menyimpan
packs-review-take =
    { $count ->
       *[other] Isi { $count } kolom
    }
packs-lookup-searched = Dicari { $date }.
packs-lookup-again = Cari lagi
packs-lookup-again-after = .
packs-lookup-unreachable = Tidak dapat menghubungi { $stores } kali ini.
packs-lookup-also-look = Coba juga di
packs-lookup-links-and = { " " }dan{ " " }
packs-lookup-browser-only = (hanya dapat dicari di browser Anda); tempel alamat halamannya di bawah.
packs-lookup-open = Cari di toko…
packs-store-placeholder = Fab, itch.io, Humble Bundle…
packs-seller = Penjual
packs-seller-placeholder = Siapa pembuatnya
packs-license-label = Lisensi
packs-license-placeholder = Fab Standard License, CC BY 4.0…
packs-license-tier-label = Tingkat lisensi
packs-license-tier-placeholder = Personal, Professional…
# A checkbox under the license: on Save, the pack's assets with a license of their own go by the pack's instead.
packs-own-licenses =
    { $count ->
       *[other] { $count } aset punya lisensi sendiri: buat mengikuti lisensi paket juga
    }
packs-store-page = Halaman toko
packs-store-text = Deskripsi dari toko
packs-store-text-placeholder = Tempel teks listingnya, atau biarkan kosong untuk mengambilnya dari halaman toko.
packs-store-text-fetch = Menyimpan akan mengambil deskripsi dari halaman toko.
packs-readme = README yang ditemukan di paket
packs-save-retag = Simpan dan jalankan ulang pemberi tag LLM

## AssetDetail.vue

asset-lazy-3d-viewer = penampil 3D
asset-lazy-text = teks
asset-lazy-text-viewer = penampil teks
asset-lazy-image-viewer = penampil gambar
asset-lazy-material-preview = pratinjau material
asset-lazy-material-viewer = penampil material
asset-lazy-sprite-player = pemutar sprite
asset-lazy-sheet-view = penampil lembar sprite
asset-rel-texture = tekstur
asset-rel-buffer = data geometri
asset-rel-material = berkas material
asset-rel-animation = animasi
asset-rel-library = berkas tertaut
asset-rel-guess = mungkin terkait
asset-rel-sidecar = detail toko
asset-rel-variant = varian
asset-rel-sprite = sprite
asset-rel-sample = sampel
asset-rel-options = opsi impor
asset-role-map = map { $role }
asset-maps-count = { $count } map
asset-needs = Memerlukan
asset-animations = Animasi
asset-sprites = Sprite
asset-used-by = Dipakai oleh
asset-loose-sprites = Juga sebagai file terpisah
asset-in-sheet = Di lembar sprite
asset-other-formats = Format lain
asset-shown-as = Ditampilkan di pustaka sebagai
asset-conversion-failed = konversi gagal
asset-as-converting = Mengonversi…
asset-as-converting-percent = Mengonversi… { $percent }%
asset-as-queued = Dalam antrean…
asset-download = Unduh
asset-download-heading = Unduhan
asset-as-label = Unduh sebagai
asset-as-toggle = Cara lain untuk mengunduh
asset-as-original = { $format } (format asli)
asset-as-pack-files = File milik paket
asset-as-size = Ukuran
asset-as-full-size = Ukuran penuh
asset-as-up-to = Hingga { $size } px
asset-as-hint = Pilih ukuran atau format lain
asset-meta-size = Ukuran
asset-meta-length = Durasi
asset-meta-sample-rate = Laju sampel
asset-meta-channels = Kanal
asset-meta-mono = Mono
asset-meta-stereo = Stereo
asset-meta-bit-depth = Kedalaman bit
asset-meta-bits = { $bits }-bit
asset-meta-color-space = Ruang warna
# How a texture's engine reads its values: "sRGB" (not translated), or this: used as they are, as for roughness.
asset-meta-linear = Linear
asset-meta-level = Level
asset-meta-level-value = puncak { $peak } dBFS, RMS { $rms } dBFS
asset-meta-level-clips = puncak { $peak } dBFS, RMS { $rms } dBFS, terpotong (clipping)
asset-meta-loop = Loop
asset-meta-loop-value = { $start } sampai { $end }
asset-meta-playback = Pemutaran
asset-meta-one-shot = Sekali putar
asset-meta-envelope = Selubung
asset-meta-envelope-times = serangan { $attack }, ekor { $tail }
asset-meta-envelope-hit = pukulan
asset-meta-envelope-swell = membesar
asset-meta-envelope-sustained = bertahan
asset-meta-tone = Warna nada
asset-meta-tone-value = kecerahan { $khz } kHz, derau { $noise }%
asset-meta-pitch = Tinggi nada
asset-meta-pitch-rises = naik { $octaves } oktaf
asset-meta-pitch-falls = turun { $octaves } oktaf
asset-meta-loops-cleanly = Berulang mulus
asset-meta-tempo = Tempo
asset-meta-tempo-heard = sekitar { $bpm } BPM, menurut pendengaran
asset-meta-tempo-heard-or = sekitar { $bpm } BPM (atau { $alt }), menurut pendengaran
asset-meta-key = Kunci nada
asset-meta-key-value = { $key } ({ $camelot })
asset-meta-key-heard = { $key }, menurut pendengaran
music-key-major = { $note } mayor
music-key-minor = { $note } minor
asset-meta-root-note = Nada dasar
asset-meta-cue-markers = Penanda cue
asset-meta-library = Pustaka
asset-meta-keywords = Kata kunci
asset-meta-title = Judul
asset-meta-artist = Artis
asset-meta-album = Album
asset-meta-genre = Genre
asset-meta-made-with = Dibuat dengan
asset-meta-generator = Generator
asset-meta-everything-with = Tampilkan semua yang bertag { $tag }
asset-meta-saved-with = Disimpan dengan
asset-meta-color-mode = Mode warna
asset-meta-layers = Layer
asset-meta-range = Rentang
asset-meta-hdr = HDR (pratinjau di-tone-map)
asset-meta-format = Format
asset-meta-large-document = Dokumen besar (PSB)
asset-meta-ai = AI
asset-meta-ai-made = Dibuat dengan AI generatif
asset-meta-ai-edited = Diedit dengan AI generatif
asset-meta-ai-how-metadata = metadata
asset-meta-ai-how-generator = pengaturan generator
asset-meta-ai-how-iptc = jenis sumber digital IPTC
asset-meta-ai-says = { $made }, menurut { $how }-nya
asset-meta-ai-by-says = { $made } ({ $by }), menurut { $how }-nya
asset-meta-provenance = Asal-usul
asset-meta-c2pa = Memiliki C2PA Content Credentials
asset-meta-compression = Kompresi
asset-meta-note = Catatan
asset-meta-maps = Map
asset-meta-sizes =
    { $count ->
       *[other] Ukuran
    }
asset-meta-triangles = Segitiga
asset-meta-vertices = Verteks
asset-meta-meshes = Mesh
asset-meta-materials = Material
asset-meta-animations = Animasi
asset-meta-skins = Skin
asset-meta-import-options = Opsi impor
asset-meta-unreal-asset = Aset Unreal
asset-meta-unreal-saved-with = { $class }, disimpan dengan UE { $engine }
asset-meta-package = Paket Unreal
asset-meta-cooked = Cooked (build game): pratinjau dan sumber dihapus
asset-meta-tiling = Tiling
asset-meta-seamless = Mulus di kedua sumbu
asset-meta-analysis-error = Tidak dapat membaca berkas ini sepenuhnya: { $error }
asset-copy-blocked = Tidak dapat menyalin: browser memblokirnya
asset-save-error = Tidak dapat menyimpan: { $error }
asset-tag-removed = { $tag } dihapus
asset-tag-restored = { $tag } dipasang kembali
asset-tags-added = { $count } tag ditambahkan
asset-tags-accepted =
    { $count ->
        [one] { $count } tag tebakan dipertahankan
       *[other] { $count } tag tebakan dipertahankan
    }
asset-reviewed = Ditinjau
asset-reviewed-on-title = Ditinjau: aturan dan AI tidak mengubah tag-nya. Klik untuk menghapus tanda (R)
asset-reviewed-off-title = Tandai sudah ditinjau, agar aturan dan AI tidak mengubah tag-nya (R)
asset-reviewed-on = Ditandai sudah ditinjau
asset-reviewed-off = Tanda ditinjau dihapus
# $name is an asset's name.
asset-reviewed-on-named = { $name } ditandai sudah ditinjau
asset-reviewed-off-named = Tanda ditinjau dihapus dari { $name }
asset-undo = Urungkan
asset-play-error = Tidak dapat memutar berkas ini: { $error }
asset-copied-hash = Hash disalin
asset-copied-toml = toml disalin
asset-copied-id = ID disalin
asset-copied-link = Tautan disalin
asset-origin-before = Berkas ini dulunya
asset-origin-class-engine = , sebuah { $class } yang disimpan oleh UE { $engine }.
asset-origin-class = , sebuah { $class }.
asset-origin-engine = { " " }yang disimpan oleh UE { $engine }.
asset-origin-end = { "." }
asset-origin-editor = Unreal Editor mengekspornya pada { $date }.
asset-origin-editor-notes = Unreal Editor mengekspornya pada { $date } ({ $notes }).
asset-origin-hoard = Hoard membacanya dari paket Unreal pada { $date }.
asset-origin-hoard-notes = Hoard membacanya dari paket Unreal pada { $date } ({ $notes }).
asset-origin-download = Unduh .{ $ext } asli
asset-origin-discarded = Paket Unreal asli dibuang setelah dikonversi.
# An asset's history, a section near the bottom of its details: each change made to it, the latest first.
history-heading = Riwayat
history-loading = Memuat…
history-none = Belum ada yang diubah di sini.
history-load-failed = Tidak dapat memuat riwayat: { $error }
# Who made a group of changes. $who is a person's name.
history-by-ai = AI
history-by-rule = Sebuah aturan
history-by-someone = Seseorang
history-by-app = { $who } melalui aplikasi
history-by-assistant = { $who } melalui asisten
history-field-description = Deskripsi
# One change to a tag. "Kept" is a person accepting a tag the AI or a rule suggested.
history-tag-added = Tag { $tag } ditambahkan
history-tag-removed = Tag { $tag } dilepas
history-tag-kept = Tag usulan { $tag } dipertahankan
history-tag-changed = Tag { $tag } diubah
history-unit-joined = Ditambahkan ke { $unit } sebagai { $role }
history-unit-left = Dikeluarkan dari { $unit } (sebelumnya { $role })
history-unit-role = Di { $unit }: { $from } → { $to }
history-unit-gone = entitas yang sudah dihapus
history-reviewed = Ditandai sudah ditinjau
history-unreviewed = Ditandai belum ditinjau
# One change to a field. $field is its name (Name, Category, Rating…), $from and $to what it was and became.
history-set = { $field }: diatur ke { $to }
history-cleared = { $field }: dikosongkan (sebelumnya { $from })
history-changed = { $field }: { $from } → { $to }
# Beside each change, for those who can edit: puts back what it was before that change.
history-revert = Urungkan
history-revert-title = Kembalikan seperti sebelum perubahan ini
history-reverted = Diurungkan: { $change }
history-revert-failed = Tidak dapat mengurungkan: { $error }
asset-details = Detail aset
asset-in-pack = di
asset-previous = Aset sebelumnya
asset-next = Aset berikutnya
asset-favorite = Favorit
asset-favorite-on-title = Ada di favorit Anda (F untuk mengeluarkannya)
asset-favorite-off-title = Tambahkan ke favorit Anda (F)
asset-share = Bagikan
asset-share-title = Bagikan tautan ke aset ini (siapa pun yang membukanya masuk ke Hoard terlebih dahulu)
asset-layout-panel = Tampilkan di panel samping
asset-layout-page = Tampilkan satu halaman penuh
asset-layout-page-title = Tampilkan satu halaman penuh: pratinjau besar di samping detail
asset-close = Tutup detail
asset-rename-title = Klik untuk mengganti nama
asset-name = Nama
asset-views-alt = Model dari empat arah
asset-inspect-aria = Periksa { $name } dalam layar penuh
asset-inspect-title = Periksa: zoom, ubin, kanal
asset-playback-position = Posisi pemutaran
asset-playback-value = { $current } dari { $duration }
asset-pause = Jeda
asset-play = Putar
asset-waveform-drawing = Menggambar bentuk gelombang…
asset-waveform-skipped = Tidak ada bentuk gelombang untuk berkas sebesar ini
asset-play-animation = Putar sebagai animasi
asset-show-views = Tampilkan lembar empat sisi yang dilihat pemberi tag
measured-heading = Tampilan terukur
measured-material = Bahan
measured-weight = Berat
measured-front = Depan
measured-unknown = Tidak diketahui
measured-guessed-word = Ditebak dari kata “{ $word }” di nama, tag, atau materialnya
measured-estimated-solid = Perkiraan: { $volume } m³ padat × { $density } kg/m³ ({ $material })
measured-estimated-walls = Perkiraan: { $area } m² dinding { $wall } mm × { $density } kg/m³ ({ $material }), kasar
measured-weight-invalid = Ketik berat dalam kilogram, misalnya 2,5
measured-make-front-view = Jadikan tampilan { $view } sebagai depan
measured-view-right = kanan
measured-view-back = belakang
measured-view-left = kiri
measured-material-wood = Kayu
measured-material-metal = Logam
measured-material-plastic = Plastik
measured-material-glass = Kaca
measured-material-ceramic = Keramik
measured-material-stone = Batu
measured-material-concrete = Beton
measured-material-fabric = Kain
measured-material-paper = Kertas
measured-material-organic = Bahan organik
measured-material-rubber = Karet
measured-material-leather = Kulit
measured-weight-after-views = Dihitung setelah tampilan terukur digambar
measured-front-set = Sisi { $side } berkas, diatur manual
measured-front-file = Seperti di berkasnya (+z)
measured-front-saved = Depan disimpan. Tampilan berputar menyesuaikan.
measured-alt = Model dari enam arah di atas kisi metrik: 3/4, depan, kanan, belakang, kiri, dan atas
measured-failed = Tampilan terukur model ini tidak dapat digambar.
measured-is-front = Depan
measured-make-front = Jadikan ini bagian depan
measured-piece = Bagian
measured-whole-file = Seluruh berkas
asset-palette = Warna dalam gambar
asset-swatch-title = { $hex }, { $percent }% dari gambar. Cari aset dengan warna ini
asset-swatch-aria = Cari aset dengan { $hex }, { $percent }% dari gambar ini
asset-more-like-this = Lainnya yang mirip ini
asset-desc-label = Deskripsi Anda
asset-desc-placeholder = Apa ini, di mana Anda akan memakainya…
asset-save = Simpan
asset-cancel = Batal
asset-desc-family = Disimpan ke semua { $count } varian
asset-desc-edit = Edit deskripsi
asset-desc-write = Tulis deskripsi
asset-desc-ai = Ditulis oleh AI
asset-desc-file = Dari berkas
asset-desc-store-before = Dari
asset-desc-store-page = halaman { $store }
asset-desc-store-page-unnamed = halaman toko
asset-desc-store-after = (seluruh paket)
asset-less = Lebih sedikit
asset-more = Selengkapnya
asset-tags = Tag
asset-tag-add-label = Tambahkan tag
asset-tag-add-placeholder = Tambahkan tag, mis. mood:tense
asset-apply-family = Terapkan perubahan ke semua { $count } varian
asset-tags-accept-all =
    { $count ->
        [one] Pertahankan { $count } tebakan
       *[other] Pertahankan { $count } tebakan
    }
asset-tags-accept-all-title = Pertahankan semua tag yang ditebak aturan dan AI sebagai tag Anda sendiri
# Before a list of tags someone removed, which the taggers won't put back; each can be clicked to restore it.
asset-tags-rejected = Ditolak:
asset-tag-restore-title = Pasang kembali { $tag }
asset-tags-also-under = Juga di bawah:
# Under the tag box: tags that assets which look like this one have and it doesn't, each added with a click.
asset-tags-from-similar = Yang mirip punya:
asset-tag-suggest-title = Tambah { $tag }
asset-details-heading = Detail
asset-field-category = Kategori
asset-field-license = Lisensi
asset-field-source = Sumber
asset-field-rating = Peringkat
# Shown in place of an empty value, to fill it in.
asset-field-add = Tambah
asset-field-new = Tambah kolom
asset-field-name = Nama kolom
asset-field-value = Nilai
# After a license the asset gets from its pack rather than its own.
asset-field-from-pack = dari paket
asset-field-license-placeholder = Misalnya CC0 atau CC-BY 4.0
asset-field-remove-placeholder = Kosongkan untuk menghapus
# $field is a field's name, like "License".
asset-field-edit-title = Edit { $field }
asset-field-saved = { $field } disimpan
asset-field-cleared = { $field } dikosongkan
asset-rate =
    { $count ->
        [one] { $count } bintang
       *[other] { $count } bintang
    }
asset-rated =
    { $count ->
        [one] Diberi peringkat { $count } bintang
       *[other] Diberi peringkat { $count } bintang
    }
asset-rating-clear-title = Klik lagi untuk menghapus peringkat
asset-rating-cleared = Peringkat dikosongkan
# An asset's rating: the star it has now, clicked again, takes it down to one fewer.
asset-rating-down-title =
    { $count ->
       *[other] Klik lagi untuk { $count } bintang
    }
asset-collections = Koleksi
asset-collection-remove = Keluarkan dari { $name }
asset-collection-add-another = Tambahkan ke koleksi lain
asset-collection-add = Tambahkan ke koleksi
asset-units = Entitas
asset-unit-add = Tambahkan ke entitas
asset-unit-add-another = Tambahkan ke entitas lain
asset-unit-make = Buat entitas dari ini
asset-unit-remove = Keluarkan dari { $name }
song-parts = Bagian
song-part-of = Bagian dari
song-edit = Edit bagian
song-ungroup = Pisahkan
song-ungrouped = { $name } menjadi suara terpisah lagi
song-take-out = Keluarkan { $name } dari lagu
song-taken-out = { $name } berdiri sendiri lagi
song-made = { $name } sekarang menjadi satu lagu
song-change-failed = Tidak dapat mengubah lagu: { $error }
song-maybe = Mungkin termasuk lagu ini
song-maybe-with = Mungkin satu lagu dengan
song-maybe-note = Namanya cocok, tetapi rekamannya tidak jelas terdengar sama.
song-add = Tambahkan
song-turn-down = Jangan sertakan
song-field-section = Segmen
song-field-number = Nomor
song-field-version = Versi
song-field-layer = Layer
song-version-placeholder = mis. instrumental
song-layer-placeholder = mis. drum
song-original = Asli
song-keep-looping = Terus ulangi loop
song-next = Berikutnya: { $part }
song-next-title = Berlanjut saat putaran loop ini selesai
song-section-whole = Lagu utuh
song-section-intro = Intro
song-section-loop = Loop
song-section-part = Bagian
song-section-transition = Transisi
song-section-ending = Akhir
song-section-outro = Outro
song-section-stinger = Stinger
asset-used-in = Dipakai di
asset-used-in-title = Tampilkan isi { $name }
asset-used-in-synced = disinkronkan { $when }
asset-maps = Map
asset-show-more = Tampilkan { $count } lagi
asset-materials-heading =
    { $count ->
       *[other] Material
    }
asset-material-maps-aria = { $name }: map
asset-variants = Varian ({ $count } versi)
asset-fit-animations = Animasi yang cocok ({ $count })
asset-fit-characters = Karakter yang cocok ({ $count })
asset-copies = Salinan identik
asset-copies-note = Byte yang sama disimpan sekali; paket-paket ini juga menyertakan berkas ini.
asset-near-copies = Salinan hampir sama
asset-near-copies-note = Hal yang sama dalam ukuran, laju sampel, atau format lain. Salinan terbaik ditandai.
asset-near-copies-best = Hal yang sama dalam ukuran, laju sampel, atau format lain. Ini salinan terbaik.
asset-near-best = terbaik
asset-unreal-converted = Dikonversi dari Unreal
asset-piece-heading = Satu bagian dari sebuah berkas
asset-piece-before = Hoard memotongnya dari
asset-piece-after = pada { $date }. Berkas itu tetap seperti semula, beserta bagian lainnya.
asset-rule-converted = Dikonversi oleh aturan
# Followed by the original file's name: "A conversion rule made this GLB on 3 May 2026 from tree.obj".
asset-rule-was = Aturan konversi membuat { $format } ini pada { $date } dari
asset-rule-kept-until = Berkas asli disimpan sampai { $date }.
asset-rule-rebuilt = FLAC menyimpan semua yang ada di WAV, sehingga WAV bisa diunduh atau dikembalikan persis seperti semula kapan saja.
asset-rule-put-back = Kembalikan berkas asli
asset-rule-put-back-title = Kembalikan { $file }?
asset-rule-put-back-body = Berkas hasil konversi dihapus dan berkas asli kembali ke tempatnya, beserta tag, koleksi, dan tautannya. Sejak itu aturan konversi tidak akan mengubahnya lagi.
asset-rule-put-back-done = { $file } sudah dikembalikan
asset-rule-let-go = Berkas asli dihapus setelah masa simpan berkas asli yang diatur di Pengaturan habis.
asset-unreal-package = Dari paket Unreal
asset-ue-needs-editor-before = Menunggu Unreal Editor: { $reason }. Di mesin yang terpasang Unreal, jalankan
asset-ue-needs-editor-after = dan hasilnya kembali sebagai FBX.
asset-ue-editor-path = path ke UnrealEditor-Cmd
asset-ue-unsupported = Disimpan sebagai paket Unreal: { $reason }.
asset-ue-failed = Konversi gagal: { $reason }
asset-recovered = Berkas .{ $ext } asli tersimpan di dalam paket Unreal ini, dan Hoard mengeluarkannya.
asset-recovered-download = Unduh .{ $ext }
asset-ue-meshes-before = Mesh dan animasi disimpan dalam format khusus Unreal. Konversi paketnya (halaman paket, Lainnya), lalu jalankan
asset-ue-meshes-after = di samping instalasi Unreal Editor untuk mendapatkan FBX.
asset-ue-registry-tags = { $count } tag asset registry
asset-file = Berkas
asset-bytes = Byte
asset-source = Sumber
asset-path = Path
asset-take-of = Satu dari { $count } klip dari { $file }
asset-take-show-all = Tampilkan semua
asset-path-open-folder = Lihat apa lagi yang ada di { $folder }
asset-download-parts = Unduh semua { $count } bagian
asset-download-maps = Unduh semua { $count } map
asset-download-linked = Unduh bersama { $count } berkas tertaut
asset-download-only-title = Hanya berkas ini, tanpa berkas yang dipakainya
asset-download-only = Hanya berkas ini
asset-include-animations = Sertakan animasi dalam .zip
asset-include-character = Sertakan karakter { $name }
asset-copy-toml = Salin entri hoard.toml
asset-copy-id = Salin ID
asset-actions = Tindakan lainnya
asset-teach = Ajari Hoard berkas ini
asset-teach-title = Jelaskan berkas toko ini agar Hoard dapat membacanya (Pengaturan → Berkas toko)
asset-archive = Arsipkan
asset-archive-title = Keluar dari pencarian sampai dipulihkan atau dihapus permanen, dari Arsip

## ImageViewer.vue

image-channel-red = Kanal merah
image-channel-green = Kanal hijau
image-channel-blue = Kanal biru
image-channel-alpha = Kanal alfa
image-channel-title = { $channel } ({ $key })
image-bg-checker-title = Latar kotak-kotak (K untuk berganti)
image-bg-black-title = Latar hitam (K untuk berganti)
image-bg-gray-title = Latar abu-abu (K untuk berganti)
image-bg-white-title = Latar putih (K untuk berganti)
image-bg-checker = latar kotak-kotak
image-bg-black = latar hitam
image-bg-gray = latar abu-abu
image-bg-white = latar putih
image-inspect-aria = Periksa { $name }
image-preview-size = pratinjau { $width }×{ $height }, { $bytes }
image-preview = pratinjau
image-resolution = Resolusi
image-full-title = Muat gambar penuh { $width }×{ $height } (F); memperbesar melebihi pratinjau juga memuatnya
image-full-loading = Memuat resolusi penuh…
image-full-failed = Resolusi penuh tidak termuat: coba lagi
image-full = Resolusi penuh
image-zoom = Zoom
image-zoom-out-title = Perkecil (−)
image-zoom-out = Perkecil
image-zoom-in-title = Perbesar (+)
image-zoom-in = Perbesar
image-fit-title = Sesuaikan (0)
image-fit = Sesuaikan
image-actual-title = Piksel sebenarnya (1)
image-view = Tampilan
image-tile-title = Ubin 3×3 untuk memeriksa sambungan (T)
image-tile = Ubin
image-channels = Kanal
image-close = Tutup (Esc)
image-failed = Gambar ini tidak dapat dimuat.
image-loading = Memuat…
image-key-gestures = Gulir atau cubit untuk zoom · seret untuk menggeser · klik dua kali untuk memperbesar atau menyesuaikan
image-key-tile = ubin
image-key-background = latar
image-key-full = resolusi penuh
image-key-channels = kanal

## SpritePlayer.vue

sprite-frame-aria = { $name }, bingkai { $frame } dari { $count }
sprite-failed = Yang ini tidak dapat diputar.
sprite-loading = Memuat bingkai…
sprite-previous = Bingkai sebelumnya
sprite-next = Bingkai berikutnya
sprite-pause = Jeda animasi
sprite-play = Putar animasi
sprite-animation = Animasi
sprite-all-frames = Semua bingkai
sprite-grid-title = Cara lembar dipotong menjadi bingkai
sprite-columns = Kolom
sprite-rows = Baris
sprite-fps-aria = Bingkai per detik
sprite-fps = fps

## Penampil lembar sprite (SheetView.vue) dan format unduhannya (AssetDetail.vue)

# Counts under the sheet's preview, joined with " · ".
sheet-sprites =
    { $count ->
       *[other] { $count } sprite
    }
sheet-pages =
    { $count ->
       *[other] { $count } halaman
    }
sheet-animations =
    { $count ->
       *[other] { $count } animasi
    }
# The box that narrows the list of sprites by name.
sheet-find = Cari sprite
# Under the list of sprites when more match than it draws.
sheet-showing = Menampilkan { $shown } dari { $total }
sheet-no-match = Tidak ada sprite yang namanya memuat itu.
sheet-failed = Lembar ini tidak dapat dibaca.
sheet-loading = Memuat lembar…
# Under "Download as" when a sprite sheet format is picked: what the format can say, and so how the sheet comes out
# in it. Sprites are turned to fit more on a page only in formats that can say so.
sheet-note-hoard = Format milik Hoard sendiri: halaman apa adanya, sprite diputar ke arah mana pun dan dipangkas, dengan animasi dan durasi tiap bingkai.
sheet-note-texturepacker = Sprite diputar searah jarum jam dan dipangkas, dengan animasi menurut nama, seperti yang dibaca PixiJS dan Phaser.
sheet-note-clockwise = Sprite diputar searah jarum jam dan dipangkas. Format ini tidak dapat menyimpan animasi: bingkai dikenali dari nama bernomornya.
sheet-note-libgdx = Sprite diputar berlawanan arah jarum jam dan dipangkas. Format ini tidak dapat menyimpan animasi: bingkai dikenali dari nama bernomornya.
sheet-note-godot-frames = Sprite tidak pernah diputar, bagian yang dipangkas disimpan sebagai margin, dengan animasi dan durasi tiap bingkai.
sheet-note-godot-tileset = Ubin tidak pernah diputar atau dipangkas, ditata pada kisi seukuran ubin, dan gambar dibiarkan apa adanya jika sudah berada pada kisi.
sheet-note-grid = Setiap sprite tegak pada seluruh kanvasnya, dalam sel yang semuanya berukuran sama, untuk apa pun yang memotong lembar menjadi kisi.
sheet-note-frames = Setiap sprite tegak pada seluruh kanvasnya, masing-masing sebagai PNG yang diberi nama sesuai sprite-nya.

## TextViewer.vue, TextPreview.vue dan text.ts

text-lang-config = Konfigurasi
text-lang-table = Tabel
text-lang-code = Kode
text-lang-script = Skrip
text-lang-text = Teks
text-copy-blocked = Tidak dapat menyalin: browser memblokirnya
text-read-aria = Baca { $name }
text-lines = { $count } baris
text-show-as = Tampilkan sebagai
text-tree-title = Pohon yang dapat dilipat (T)
text-tree = Pohon
text-pretty-title = Diindentasi ulang (P)
text-pretty = Rapi
text-raw-title = Seperti yang ditulis (R)
text-raw = Mentah
text-document-title = Sebagai dokumen (D)
text-document = Dokumen
text-source-title = Markdown seperti yang ditulis (R)
text-source = Sumber
text-page-title = Seperti yang ditampilkan peramban dari foldernya, terpisah dari Hoard (P)
text-page = Halaman
text-page-source-title = Halaman seperti yang ditulis (R)
text-page-aria = { $name } sebagai halaman
text-page-error = Tidak dapat membuka halaman ini: { $error }
text-fold = Lipat
text-expand-all-title = Buka semua lipatan
text-expand-all = Bentangkan semua
text-collapse-all-title = Lipat semuanya
text-collapse-all = Ciutkan semua
text-group-text = Teks
text-wrap-title = Bungkus baris panjang (W)
text-wrap = Bungkus
text-copy-title = Salin teks (C)
text-copied = Disalin
text-copy = Salin
text-download-title = Unduh berkas
text-download = Unduh
text-close = Tutup (Esc)
text-truncated = Menampilkan { $shown } pertama dari { $total }.
text-truncated-json = Menampilkan { $shown } pertama dari { $total } (pohon memerlukan seluruh berkas).
text-show-all = Tampilkan semua
text-json-error = JSON ini tidak dapat diurai: { $error }
text-contents-aria = Isi { $name }
text-loading = Memuat…
text-load-error = Tidak dapat memuat berkas ini: { $error }
text-binary = Berkas ini biner, bukan teks, jadi tidak ada yang bisa dibaca di sini. Unduh untuk membukanya dengan alatnya sendiri.
text-key-tree = pohon
text-key-pretty = rapi
text-key-raw = mentah
text-key-document = dokumen
text-key-source = sumber
text-key-page = halaman
text-key-wrap = bungkus
text-key-copy = salin
text-key-find = cari
text-key-close = tutup
text-preview-aria = Baca { $name } dalam layar penuh
text-preview-read = Baca

## JsonTree.vue dan JsonPicker.vue

json-items = { $count } item
json-keys = { $count } key
json-fold = Lipat
json-unfold = Buka lipatan
json-unfold-summary = Buka lipatan { $summary }
json-show-more = Tampilkan { $count } lagi
json-left = dari { $count } tersisa
json-picker-more = … { $count } lagi

## Penampil model 3D (ModelInspector.vue, ModelViewer.vue, modelStage.ts)

model-viewer-failed = penampil 3D tidak termuat ({ $error }); memuat ulang halaman mungkin membantu
model-loading-viewer = Memuat penampil 3D…
model-loading = Memuat model…
model-show-failed = Tidak dapat menampilkan model ini: { $error }
model-preview-failed = Tidak dapat menampilkan pratinjau model ini: { $error }
model-error-converting = server masih mengonversi model ini
model-error-converting-desktop = Hoard masih mengonversi model ini
model-error-no-loader = Tidak ada pemuat browser untuk .{ $ext }
model-dialog = Lihat { $name } dalam 3D
model-title-stats = { $triangles } segitiga · { $meshes } mesh · { $materials } material
model-triangles = { $count } segitiga
model-group-camera = Kamera
model-group-shading = Shading
model-group-background = Latar
model-group-animation = Animasi
model-group-view = Tampilan
model-group-show = Tampilkan
model-frame-title = Bingkai model (F)
model-frame = Bingkai
model-reset-title = Kembali ke tampilan awal (R)
model-reset = Setel ulang
model-turn-title = Putar perlahan (A)
model-turn = Putar
model-textures-title = Tekstur (T)
model-textures = Tekstur
model-full-res-title = Tekstur resolusi penuh (H): setiap berkas tekstur apa adanya, sebesar apa pun; jika mati, pratinjau ringan paling besar 2048 px
model-full-res = Res. penuh
model-light-title = Cahaya lingkungan (E)
model-light = Cahaya
model-grid-title = Kisi lantai (G)
model-grid = Kisi
model-bg-checker = Latar kotak-kotak
model-bg-dark = Latar gelap
model-bg-gray = Latar abu-abu
model-bg-light = Latar terang
model-bg-env = Latar lingkungan
model-bg-title = { $background } (K untuk berganti)
model-pause-title = Jeda (Spasi)
model-play-title = Putar (Spasi)
model-pause = Jeda
model-play = Putar
model-animation-clip = Klip animasi
model-animation = Animasi
model-plays-on = Diputar pada
model-plays-everywhere = Pakai di mana-mana
model-plays-everywhere-title = Putar setiap animasi dengan kerangka ini pada { $name }, termasuk di gambar mininya
model-plays-everywhere-done = Animasi dengan kerangka ini sekarang diputar pada { $name }. Gambar mininya sedang digambar ulang.
model-plays-everywhere-failed = Tidak dapat mengganti karakter tempat animasi diputar: { $error }
model-rest-pose = Pose diam
model-close-title = Tutup (Esc)
model-full-screen = Layar penuh
model-open-full-screen = Buka penampil 3D layar penuh
model-menu-fold = Lipat menu
model-menu-show = Tampilkan menu
model-view-prefix = Tampilan:{ " " }
model-menu-render = Render
model-menu-maps = Map
model-menu-inspect = Periksa
model-mode-final = Render akhir
model-mode-raw = Render mentah
model-mode-color = Warna dasar
model-mode-roughness = Roughness
model-mode-metalness = Metalness
model-mode-normal = Normal
model-mode-ao = Occlusion
model-mode-matcap = Matcap
model-mode-uv = Pemeriksa UV
model-mode-geometry = Geometri
model-mode-title = { $mode } ({ $key })
model-wireframe-title = Wireframe (W), di atas tampilan apa pun
model-wireframe = Wireframe
model-info-title = Informasi adegan (I)
model-info = Informasi adegan
model-info-close = Tutup informasi adegan
model-info-close-title = Tutup (I)
model-info-geometries = Geometri
model-info-materials = Material
model-info-textures = Tekstur
model-info-triangles = Segitiga
model-info-vertices = Verteks
model-info-units = Satuan
model-info-in-meters = Ukuran dalam meter, menurut satuan yang dinyatakan file
model-units-m = Meter
model-units-cm = Sentimeter
model-units-mm = Milimeter
model-units-in = Inci
model-units-ft = Kaki
model-units-other = 1 satuan = { NUMBER($n, maximumSignificantDigits: 3) } m
model-units-unknown = Tidak dinyatakan
model-info-no-units = Format ini tidak menyebutkan satuannya
model-info-height = Tinggi
model-info-length = Panjang
model-info-width = Lebar
model-length-units = { NUMBER($n, maximumSignificantDigits: 3) } unit
model-length-m = { NUMBER($n, maximumSignificantDigits: 3) } m
model-length-cm = { NUMBER($n, maximumSignificantDigits: 3) } cm
model-length-mm = { NUMBER($n, maximumSignificantDigits: 3) } mm
model-missing-one = Tekstur tidak ditemukan: { $name }
model-missing-some = { $count } tekstur tidak ditemukan: { $names }
model-missing-more = { $count } tekstur tidak ditemukan: { $names }…
model-missing-count = { $count } tekstur tidak ditemukan
model-guessed = Tekstur dicocokkan berdasarkan nama; berkas model tidak menyebutkan satu pun.
model-group-facing = Arah hadap
model-facing-turn = Putar seperempat
model-facing-turn-title = Putar model seperempat putaran berlawanan arah jarum jam, dilihat dari atas
model-facing-tip = Miringkan seperempat
model-facing-tip-title = Miringkan bagian atas model seperempat putaran ke depan, untuk menegakkan model yang berbaring
model-facing-save = Pakai untuk paket ini
model-facing-save-title = Putar semua model di { $pack } seperti ini. Gambar mininya digambar ulang; unduhan tetap seperti saat dibuat.
model-facing-undo = Urungkan
model-facing-undo-title = Kembali ke arah model paket saat ini
model-facing-saved = Semua model di { $pack } kini menghadap ke arah ini. Gambar mininya sedang digambar ulang.
model-facing-failed = Tidak dapat memutar model paket: { $error }
model-keys-mouse = Seret untuk mengorbit · seret klik kanan untuk menggeser · gulir untuk zoom · klik dua kali untuk membingkai
model-key-frame = bingkai
model-key-reset = setel ulang
model-key-view = tampilan
model-key-wireframe = wireframe
model-key-info = informasi adegan
model-key-textures = tekstur
model-key-full-res = tekstur res. penuh
model-key-light = cahaya
model-key-grid = kisi
model-key-background = latar
model-key-play = putar
explorer-dialog = Penjelajah mesh: terbang di antara model dalam hasil ini
explorer-title = Penjelajah mesh
explorer-group-view = Tampilan
explorer-true-size = Ukuran asli
explorer-true-size-title = Tampilkan setiap model dalam ukuran aslinya dalam meter, hingga 24 m, alih-alih disesuaikan dengan kotaknya (T)
explorer-animate = Animasikan
explorer-animate-title = Putar klip pertama setiap model beranimasi (Spasi)
explorer-orbit = Orbit
explorer-orbit-title = Seret untuk berputar mengelilingi model terpilih alih-alih melihat sekeliling (O)
explorer-open = Buka
explorer-open-title = Buka detail model ini (Enter)
explorer-size = { $x } × { $y } × { $z } m
explorer-far = Salinan jauh: { $triangles } dari { $total } segitiga, disederhanakan dalam { $ms } md
explorer-full = Muat detail penuh
explorer-full-title = Muat seluruh model sebagai ganti salinan jauhnya. Model besar bisa memakan waktu dan banyak memori.
explorer-full-loading = Memuat detail penuh…
explorer-empty = Tidak ada hasil ini yang dapat ditampilkan dalam 3D.
explorer-hud-loaded = { $loaded } dari { $total } model dimuat
explorer-hud-loading = { $count } sedang dimuat
explorer-hud-far = Salinan jauh: { $count }, ~{ $ms } md masing-masing
explorer-hud-far-title = Model yang detail digambar dari salinan lebih sederhana yang dibuat server. Waktunya adalah rata-rata lama server menyederhanakan masing-masing.
explorer-hud-memory = ~{ $mb } MB
explorer-hud-speed = Kecepatan { $speed } m/s
explorer-hud-fps = { $fps } fps
explorer-keys-mouse = Klik untuk memilih · seret untuk melihat · seret dengan tombol tengah untuk menggeser · Alt-seret untuk orbit · gulir untuk bergerak, sambil menahan tombol kanan untuk mengubah kecepatan · klik dua kali untuk membingkai · Seret dengan tombol kiri + kanan untuk menggeser
explorer-key-fly = terbang
explorer-key-down-up = turun, naik
explorer-key-faster = lebih cepat
explorer-key-open = buka
explorer-key-true-size = ukuran asli
explorer-key-orbit = orbit
explorer-key-animate = animasi
explorer-key-close = tutup

## Material (MaterialViewer.vue, MaterialPreview.vue, materials.ts)

material-role-base-color = Warna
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
material-role-specular = Spekular
material-role-opacity = Opasitas
material-role-emissive = Emisif
material-role-translucency = Translusensi
material-role-base-color-name = warna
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
material-role-specular-name = spekular
material-role-opacity-name = opasitas
material-role-emissive-name = emisif
material-role-translucency-name = translusensi
material-maps = { $count } map
material-dialog = Lihat material { $name }
material-up-to = hingga { $size }
material-repeat-size = { $size } per ulangan
material-shape-sphere = Bola
material-shape-cube = Kubus
material-shape-plane = Bidang
material-shape-title = { $shape } ({ $key })
material-group-shape = Bentuk
material-group-tiling = Tiling
material-real-title = Ukuran nyata: satu ulangan { $size }, diameter bola 2 m (T untuk berganti)
material-repeat-title = Ulangi { $n }× (T untuk berganti)
material-real = Nyata
material-repeat = { $n }×
material-height-title = Seberapa jauh height map mendorong permukaan
material-height = Height
material-height-strength = Kekuatan height
material-loading = Memuat material…
material-show-failed = Tidak dapat menampilkan material ini: { $error }
material-preview-failed = Tidak dapat menampilkan pratinjau material ini: { $error }
material-group-maps = Map
material-map-show = Tampilkan map { $map }
material-map-hide = Sembunyikan map { $map }
material-map-unused = Tidak dipakai oleh pratinjau
material-open-full-screen = Buka penampil material layar penuh
material-keys-mouse = Seret untuk mengorbit · seret klik kanan untuk menggeser · gulir untuk zoom · klik map untuk mematikannya
material-key-shape = bentuk
material-key-tiling = tiling
material-key-turn = putar

## theme.ts

theme-slate = Batu Sabak
theme-paper = Kertas
theme-linen = Linen
theme-sage = Sage
theme-lilac = Lila
theme-blush = Merona
theme-graphite = Grafit
theme-obsidian = Obsidian
theme-ember = Bara
theme-moss = Lumut
theme-aubergine = Terung
theme-oxblood = Merah Hati
theme-sky = Langit
theme-mint = Mint
theme-apricot = Aprikot
theme-lemon = Lemon
theme-midnight = Tengah Malam
theme-lagoon = Laguna
theme-neon = Neon
theme-light-slate-blurb = Biru keabuan yang sejuk
theme-light-paper-blurb = Abu-abu netral polos
theme-light-linen-blurb = Krem hangat, amber
theme-light-sage-blurb = Hijau lembut
theme-light-lilac-blurb = Ungu muda pucat
theme-light-blush-blurb = Merah mawar kusam
theme-light-sky-blurb = Biru langit cerah
theme-light-mint-blurb = Mint aqua yang sejuk
theme-light-apricot-blurb = Persik lembut, oranye
theme-light-lemon-blurb = Kuning pucat, oker
theme-dark-graphite-blurb = Abu-abu netral, tanpa rona
theme-dark-slate-blurb = Biru keabuan
theme-dark-obsidian-blurb = Hampir hitam, untuk OLED
theme-dark-ember-blurb = Arang hangat, amber
theme-dark-moss-blurb = Hitam kehijauan hutan
theme-dark-aubergine-blurb = Hitam keunguan, lila
theme-dark-oxblood-blurb = Hitam anggur, koral
theme-dark-midnight-blurb = Biru dongker pekat, biru langit
theme-dark-lagoon-blurb = Hijau toska pekat, aqua
theme-dark-neon-blurb = Nyaris hitam, merah muda terang

## texnames.ts

texnames-needs-map = Pola perlu { "{" }map{ "}" }, atau semua map dari satu material akan mendapat nama yang sama
texnames-placeholders = Pola dapat memakai { "{" }name{ "}" }, { "{" }map{ "}" } dan { "{" }size{ "}" }
texnames-bad-characters = Nama tidak boleh berisi < > : " / \ | ? atau *
texnames-no-suffix = Beri akhiran untuk map { $role }
texnames-bad-suffix = Akhiran untuk map { $role } tidak boleh berisi < > : " / \ | ? atau *
texnames-slot-no-suffix = Beri akhiran untuk “{ $slot }”
texnames-slot-bad-suffix = Akhiran untuk “{ $slot }” tidak boleh berisi < > : " / \ | ? atau *
texnames-ending-missing = Setiap akhir nama buatan sendiri perlu akhir nama yang dicari
texnames-ending-bad = Akhir nama buatan sendiri tidak boleh berisi < > : " / \ | ? atau *
texnames-ending-twice = { $ending } ada dua kali dalam akhir nama Anda
texnames-slot-metallic-roughness = Metal dan roughness
texnames-slot-specular-color = Warna spekular
texnames-slot-specular-glossiness = Spekular dan glossiness
texnames-slot-clearcoat = Clearcoat
texnames-slot-clearcoat-roughness = Roughness clearcoat
texnames-slot-clearcoat-normal = Normal clearcoat
texnames-slot-sheen-color = Warna sheen
texnames-slot-sheen-roughness = Roughness sheen
texnames-slot-transmission = Transmisi
texnames-slot-thickness = Ketebalan
texnames-slot-diffuse-transmission = Transmisi difus
texnames-slot-diffuse-transmission-color = Warna transmisi difus
texnames-slot-iridescence = Iridesensi
texnames-slot-iridescence-thickness = Ketebalan iridesensi
texnames-slot-anisotropy = Anisotropi

## storeFormats.ts

storefiles-field-title = Judul
storefiles-field-title-hint = Judul persis dari listing. Judul ini menamai paket, dan tanpanya berkas dilewati.
storefiles-field-seller = Penjual
storefiles-field-seller-hint = Siapa pembuat atau penjualnya.
storefiles-field-license = Lisensi
storefiles-field-license-hint = Seperti yang tertulis di berkas, misalnya CC-BY-4.0.
storefiles-field-url = Halaman toko
storefiles-field-url-hint = Alamat listing, diawali http:// atau https://.
storefiles-field-words = Tag
storefiles-field-words-hint = Kata-kata untuk tag. Nilai yang dipisahkan koma akan dipecah.
storefiles-field-type = Jenis
storefiles-field-type-hint = Apa itu, misalnya “3D model” atau “surface”. Juga menjadi tag.
storefiles-field-colors = Warna
storefiles-field-colors-hint = Warnanya, sebagai tag color:.
storefiles-field-id = ID toko
storefiles-field-id-hint = ID dari toko untuk item ini: huruf, angka, _ atau -.
storefiles-field-origin = Dibuat di
storefiles-field-origin-hint = Tempat dibuat atau dipindai, untuk deskripsi.
storefiles-field-size = Ukuran
storefiles-field-size-hint = Seberapa besar, dalam kata-kata, untuk deskripsi.
storefiles-field-title-name = judul
storefiles-field-seller-name = penjual
storefiles-field-license-name = lisensi
storefiles-field-url-name = halaman toko
storefiles-field-words-name = tag
storefiles-field-type-name = jenis
storefiles-field-colors-name = warna
storefiles-field-id-name = ID toko
storefiles-field-origin-name = tempat pembuatan
storefiles-field-size-name = ukuran

## StoreFormatsPanel.vue

storefiles-load-failed = Tidak dapat memuat format berkas toko: { $error }
storefiles-remove-title = Hapus { $name }?
storefiles-remove-body = { $file } dihapus dari folder data. Paket yang sudah dibaca dengan format ini tetap menyimpan hasil bacaannya.
storefiles-remove = Hapus
storefiles-removed = { $name } dihapus.
storefiles-remove-failed = Tidak dapat menghapus { $name }: { $error }
storefiles-unread = Berkas yang tidak dibaca Hoard
storefiles-loading = Memuat…
storefiles-unread-none = Tidak ada: tidak ada berkas di pustaka yang tampak seperti berkas toko yang belum dibaca.
storefiles-unread-what = Berkas yang ada di lebih dari satu paket, atau bernama seperti berkas toko, yang tidak dibaca format mana pun.
storefiles-unread-packs = { $count } paket
storefiles-unread-example = mis. { $pack }
storefiles-teach = Ajari Hoard berkas ini
storefiles-formats = Format
storefiles-formats-what = Format milik Anda dicoba lebih dulu dan menggantikan format bawaan dengan nama yang sama.
storefiles-dir-before = Format disimpan di
storefiles-dir-after = .
storefiles-yours = Milik Anda
storefiles-built-in = Bawaan
storefiles-edit = Edit
storefiles-start-from = Mulai dari ini

## TagsPanel.vue

tags-load-failed = Tidak dapat memuat tag: { $error }
tags-rename-title = Ganti nama { $tag }?
tags-merge-title = Gabungkan { $count } tag?
tags-rename-body = { $count } asetnya mendapat { $into } sebagai gantinya, dan pemberi tag memakai nama baru mulai sekarang.
tags-merge-body = { $tags } menjadi { $into } pada hingga { $count } aset. Pemberi tag memakai { $into } mulai sekarang.
tags-rename = Ganti nama
tags-merge = Gabungkan
tags-merged = { $count } aset kini bertag { $into }
tags-merge-failed = Tidak dapat menggabungkan: { $error }
tags-forget-failed = Tidak dapat mengubahnya: { $error }
tags-find = Cari tag
tags-find-placeholder = Cari tag, mis. rock atau set:
tags-sort = Urutan
tags-sort-count = Paling sering
tags-sort-name = A–Z
tags-count = { $count } tag
tags-count-more = { $count }+ tag
tags-what = Pilih tag yang artinya sama lalu gabungkan, atau pilih satu untuk mengganti namanya.
tags-new-name = Nama baru
tags-merge-into = Gabungkan ke
tags-saved-as-before = Disimpan sebagai
tags-saved-as-after = { "" }
tags-cancel = Batal
tags-loading = Memuat…
tags-none = Tidak ada tag.
tags-none-containing = Tidak ada tag yang mengandung “{ $text }”.
tags-browse-title = Telusuri aset bertag { $tag }
tags-browse = Telusuri
tags-merged-heading = Tag yang digabungkan
tags-merged-what = Saat pemberi tag menghasilkan salah satu nama lama ini, aset mendapat tag tujuan penggabungannya.
tags-allow-old = Izinkan nama lama lagi
tags-lookalike-heading = Tag yang mirip
tags-lookalike-what = Bentuk jamak, kata yang sama disambung, beda satu huruf, atau kata yang juga ada sebagai tag dengan namespace (red dan color:red). Menggabungkan mempertahankan nama yang lebih sering dipakai, atau yang ber-namespace, dan pemberi tag memakainya sejak itu.
tags-lookalike-merge-title = Gabungkan { $other } ke { $keep }
tags-lookalike-apart = Berbeda
tags-lookalike-apart-title = { $a } dan { $b } berarti hal berbeda: berhenti menawarkan untuk menggabungkannya
tag-page-alias-remove = Lupakan nama lama { $alias }: pemberi tag boleh memberikannya lagi alih-alih { $tag }
# A tag's own page, above the results while that one tag is browsed. How many assets have it.
tag-page-count = { $count } aset
# Old names merged into the tag ($names, separated by commas).
tag-page-aliases =
    { $count ->
       *[other] Nama lama: { $names }
    }
tag-page-aliases-label =
    { $count ->
       *[other] Nama lama:
    }
# Browsing a tag that was merged into another.
tag-page-merged = { $tag } digabungkan ke { $into }.
tag-page-show = Tampilkan { $tag }
# Shown to people who edit when the tag says nothing yet; clicking it lets them write what it means.
tag-page-describe = Jelaskan arti tag ini…
tag-page-describe-label = Arti tag ini
tag-page-describe-placeholder = Untuk apa tag ini, apa yang termasuk di dalamnya. Enter untuk menyimpan.
tag-page-describe-edit = Klik untuk mengubah
tag-page-description-saved = Arti tag disimpan
# The tag's picture: one of its assets stands for it.
tag-page-picture = Pilih gambar untuk tag ini
tag-page-picture-help = Pilih salah satu asetnya untuk mewakilinya
tag-page-picture-nothing = Tidak ada aset yang ditampilkan yang memiliki gambar.
tag-page-picture-none = Tanpa gambar
tag-page-picture-saved = Gambar diatur
tag-page-picture-removed = Gambar dihapus
tag-page-rename = Ganti nama…
tag-page-rename-title = Beri nama baru, atau nama tag lain untuk menggabungkannya ke tag itu
tag-page-rename-label = Nama baru
tag-page-save-failed = Tidak dapat menyimpan tag: { $error }
# Above a tag's name on its page: the broader tags it goes under, each a link.
tag-page-under = Di bawah
tag-page-parent-add = Taruh di bawah…
tag-page-parent-add-title = Taruh tag ini di bawah tag yang lebih luas: mencari tag itu juga akan menemukan ini
tag-page-parent-placeholder = Tag yang lebih luas, misalnya kendaraan
# The × beside a broader tag on a tag's page.
tag-page-parent-remove = Keluarkan { $tag } dari bawah { $parent }
tag-page-parent-saved = { $tag } sekarang ada di bawah { $parent }
tag-page-parent-removed = { $tag } tidak lagi di bawah { $parent }
# Before the narrower tags on a tag's page, each a link with how many assets have it.
tag-page-narrower = Lebih sempit:
tag-page-narrower-title = Mencari { $tag } juga menemukan ini
# Settings → Tags: the tags put under broader ones, as a tree.
tags-tree-heading = Lebih luas dan lebih sempit
tags-tree-what = Taruh tag di bawah tag yang lebih luas, di sini atau di halaman tagnya, dan mencari tag yang lebih luas juga menemukan semua yang ada di bawahnya.
tags-tree-none = Belum ada yang ditaruh di bawah apa pun. Coba taruh mobil di bawah kendaraan.
tags-tree-tag-label = Tag yang akan ditaruh di bawah tag yang lebih luas
tags-tree-tag-placeholder = Sebuah tag, misalnya mobil
tags-tree-goes-under = masuk di bawah
tags-tree-parent-label = Tag yang lebih luas
tags-tree-put = Taruh di bawah

## LibraryStats.vue

stats-source-human = Ditambahkan oleh orang
stats-source-ai = Disarankan oleh AI
stats-source-rule = Aturan bawaan
stats-source-meta = Dari berkas
stats-assets = Aset
stats-packs = Paket
stats-on-disk = Di disk
stats-duplicates-title = { $count } berkas adalah salinan identik byte demi byte dari berkas lain dan disimpan sekali
stats-saved-dedup = Dihemat oleh deduplikasi
stats-distinct-tags = Tag berbeda
stats-archive = Di arsip
stats-load-failed = Tidak dapat memuat detail: { $error }
stats-counting = Menghitung…
stats-as-of = Per { $time }
stats-updating = Memperbarui…
stats-by-kind = Ruang per jenis
stats-files-size = { $name }: { $count } berkas, { $size }
stats-months = Ditambahkan dalam setahun terakhir
stats-month = { $month }: { $count } aset, { $size }
stats-tagging = Pemberian tag
stats-tagged = Bertag
stats-untagged = { $count } tanpa tag
stats-described = Dideskripsikan
stats-described-assets = { $count } aset
stats-human-edited = Diedit manual
stats-human-edited-unit =
    { $count ->
       *[other] aset
    }
stats-source-different = { $count } berbeda
stats-most-used = Paling sering dipakai
stats-show-tag = Tampilkan aset { $tag }
stats-file-types = Jenis berkas
stats-biggest-packs = Paket terbesar
stats-browse-pack = Telusuri { $name }
stats-largest-files = Berkas terbesar
stats-open-file = Buka { $name }
stats-empty = Pustaka masih kosong. Tambahkan paket dan angkanya muncul di sini.

## HoardPanel.vue

hoard-title = Harta karun Anda
hoard-what = Setiap aset di pustaka adalah sepotong harta, dan jenisnya menentukan yang mana. Kumpulkan yang baru untuk menambahkannya ke tumpukan Anda.
hoard-sign-in = Masuk untuk mengumpulkan harta karun Anda sendiri.
hoard-new = Jarahan baru untuk dikumpulkan: { $count }
hoard-none-new = Tidak ada yang baru untuk dikumpulkan.
hoard-collect = Kumpulkan
hoard-unavailable = Browser ini tidak bisa menggambar harta karun: { $error }
hoard-collect-failed = Tidak bisa mencatat yang Anda kumpulkan: { $error }
hoard-arcade = Layar arkade
hoard-full-screen = Layar penuh
hoard-leave-full-screen = Keluar dari layar penuh
hoard-label = Seekor naga menjaga harta karunnya. Harta: { $count }
hoard-gold = Emas
hoard-gems = Permata
hoard-books = Buku
hoard-weapons = Senjata
hoard-bones = Tulang
hoard-tablets = Lempeng rune
hoard-paintings = Lukisan
hoard-potions = Ramuan

## UpdatesPanel.vue

updates-saved = Hoard akan memanggilnya saat pembaruan siap
updates-saved-none = Tidak ada alamat yang dipanggil
updates-save-failed = Tidak dapat menyimpan
updates-call-answered = Alamat itu menjawab { $result }
updates-call-refused = Alamat itu tidak menerima permintaan: { $result }
updates-call-failed = Tidak dapat memanggilnya
updates-called = Dipanggil { $when } untuk { $version }: { $result }
updates-called-failed = Dipanggil { $when } untuk { $version }: { $result }. Hoard mencoba lagi dalam satu jam.
updates-latest = Hoard { $version } adalah rilis terbaru.
updates-out = Hoard { $version } sudah rilis.
updates-out-idle = Hoard { $version } sudah rilis; akan memanggil dalam beberapa menit, selagi tidak ada yang berjalan.
updates-out-busy = Hoard { $version } sudah rilis; menunggu sampai tidak ada yang berjalan ({ $work }).
updates-busy-more = { $count } lainnya
updates-busy-jobs = { $count } pekerjaan menunggu
updates-busy-uploads = { $count } unggahan
updates-list-separator = ,{ " " }
updates-what = Saat rilis baru keluar, Hoard dapat memanggil sebuah alamat begitu tidak ada yang berjalan (tidak ada unggahan, pekerjaan, konversi, atau pemeliharaan), sehingga apa pun yang memperbarui container-nya tidak memulai ulang Hoard di tengah unggahan. Hoard mengirim POST dengan rilis dalam body JSON. Ini memerlukan pemeriksaan rilis di atas.
updates-url = Alamat yang dipanggil
updates-url-placeholder = Tidak ada (mis. http://watchtower:8080/v1/update?container=hoard&async=true)
updates-auth = Authorization
updates-auth-saved = Tersimpan (ketik untuk mengganti)
updates-auth-placeholder = Tidak ada (mis. Bearer my-token)
updates-remove = Hapus
updates-save = Simpan
updates-call-now-title = Apa pun yang terhubung dengannya akan berjalan
updates-call-now = Panggil sekarang
updates-what-calls = Apa yang dapat dipanggilnya?
updates-watchtower = HTTP API Watchtower
updates-watchtower-at = :{ " " }
updates-watchtower-with = , dengan{ " " }
updates-watchtower-token = { " " }dan token dari{ " " }
updates-watchtower-its = { " " }(dengan endpoint{ " " }
updates-watchtower-endpoint = { " " }diaktifkan).
updates-portainer = Webhook Portainer
updates-portainer-rest = { " " }di stack atau container Hoard, dengan re-pull image aktif. Tokennya ada di URL.
updates-script = Skrip di host
updates-script-listener = { " " }di balik pendengar webhook (seperti{ " " }
updates-script-runs = ) yang menjalankan{ " " }
updates-script-end = .
updates-others = Home Assistant, n8n
updates-others-rest = { " " }atau apa pun yang menerima webhook.
updates-poll-before = Atau lewati alamat: skrip dengan token akses dapat memeriksa{ " " }
updates-poll-until = { " " }secara berkala sampai{ " " }
updates-poll-and = { " " }terisi dan{ " " }
updates-poll-after = { " " }bernilai true, lalu tarik dan mulai ulang Hoard.

## MaintenancePanel.vue

maintenance-load-failed = Tidak dapat memuat Pemeliharaan
maintenance-reanalyze-title = Analisis ulang semua paket?
maintenance-reanalyze-body = Setiap berkas dibaca lagi, yang bisa lama sekali untuk pustaka yang besar; paket tampil sedang diproses sampai gilirannya tiba. Nama, tag, dan catatan Anda sendiri tetap ada.
maintenance-reanalyze-confirm = Analisis ulang
maintenance-gc-title = Hapus berkas yang tidak dipakai?
maintenance-gc-body = Berkas tersimpan yang tidak dirujuk apa pun di pustaka dihapus permanen. Paket di arsip tetap menyimpan berkasnya.
maintenance-gc-confirm = Hapus
maintenance-start-failed = Tidak dapat memulai “{ $task }”
maintenance-just-now = baru saja
maintenance-minutes-ago = { $count } mnt yang lalu
maintenance-hours-ago = { $count } j yang lalu
maintenance-took-seconds = { $count } dtk
maintenance-took-minutes = { $count } mnt
maintenance-took-hours = { $hours } j
maintenance-loading = Memuat…
maintenance-running = Berjalan…
maintenance-starting = Memulai…
maintenance-run = Jalankan
maintenance-stop = Hentikan
maintenance-stopping = Menghentikan…
maintenance-stop-failed = Tidak dapat menghentikan “{ $task }”
maintenance-started = { $detail } · dimulai { $when }
maintenance-starting-detail = Memulai
maintenance-finished = Selesai:{ " " }
maintenance-failed = Gagal:{ " " }
maintenance-never-run = Belum pernah dijalankan
maintenance-history = Riwayat proses
maintenance-col-task = Tugas
maintenance-col-finished = Selesai
maintenance-col-took = Durasi
maintenance-col-result = Hasil
maintenance-script-before = Pencadangan dan pemeriksaan kerusakan juga dapat dijalankan dari skrip:{ " " }
maintenance-script-comma = ,{ " " }
maintenance-script-and = { " " }dan{ " " }
maintenance-script-after = . Proses tersebut juga muncul di sini.

## SettingsPage.vue

settings-title = Pengaturan
settings-loading = Memuat…
settings-find = Cari pengaturan
settings-find-none = Tidak ada pengaturan yang cocok dengan “{ $query }”.
settings-load-failed = Tidak dapat memuat pengaturan: { $error }
settings-page-appearance = Tampilan
settings-page-appearance-blurb = Bahasa, tema, ukuran teks dan jarak, serta apa yang ditampilkan ubin dan bilah atas. Hanya disimpan di browser ini.
settings-page-dragon = Naga
settings-page-dragon-blurb = Timbunan harta nagamu: setiap aset di pustaka adalah sepotong hartanya.
settings-page-library = Pustaka
settings-page-library-blurb = Isi Hoard: seberapa besar, terdiri dari apa, bagaimana pertumbuhannya, dan seberapa baik tag-nya. Item yang diarsipkan tidak dihitung.
settings-page-copies = Salinan hampir sama
settings-page-copies-blurb = File yang merupakan gambar, suara, atau model yang sama dalam ukuran, laju sampel, atau format lain, yang paling banyak memakan ruang lebih dulu. Yang terbaik di setiap kelompok ditandai; tidak ada yang dihapus.
copies-loading = Mencari salinan hampir sama…
copies-refreshing = Pustaka telah berubah sejak ini ditemukan. Mencari lagi…
copies-none = Tidak ada salinan hampir sama: setiap gambar, suara, dan model hanya ada sekali di sini.
copies-load-failed = Tidak dapat menampilkan salinan hampir sama: { $error }
copies-sum = Kelompok salinan hampir sama: { $count }. Salinan yang bukan terbaik memakan { $size }.
copies-set = Kelompok { $n }
copies-set-wasted = { $size } di salinan yang bukan terbaik
copies-more = Tampilkan lebih banyak ({ $count } lagi)
settings-page-tags = Tag
settings-page-tags-blurb = Semua tag di pustaka. Gabungkan tag yang artinya sama, atau ganti nama satu tag; pemberi tag memakai nama baru sejak saat itu.
settings-page-store-files = Berkas toko
settings-page-store-files-blurb = Berkas yang disertakan toko di samping karyanya, yang dibaca Hoard untuk menamai paket dan memberi kredit kepada pembuatnya. Ajari Hoard berkas yang belum dikenalnya, dan bagikan apa yang Anda ajarkan.
settings-page-locations = Lokasi pustaka
settings-page-locations-blurb = Folder di server yang menampung pustaka: folder tempat Hoard menyimpan berkas, dan folder berisi paket yang diindeksnya di tempat.
settings-page-locations-blurb-desktop = Folder yang menampung pustaka: folder tempat Hoard menyimpan berkas, dan folder berisi paket yang diindeksnya di tempat.
settings-page-tools = Alat
settings-page-tools-blurb = Program luar yang dipakai Hoard untuk mengonversi dan membaca berkas.
settings-page-ai = Penandaan AI
settings-page-ai-blurb = Model AI menamai, mendeskripsikan, dan memberi tag paket baru, di samping aturan bawaan. Tag-nya ditandai sebagai saran.
settings-page-search-blurb = Cari gambar berdasarkan isinya dan suara berdasarkan bunyinya, bukan hanya namanya, dan temukan hal yang sejenis, bukan hanya yang sewarna.
settings-page-search-tab = Pencarian
settings-page-adding = Menambahkan paket
settings-page-adding-blurb = Apa yang dilakukan Hoard dengan paket saat ditambahkan, selain membaca dan memberinya tag.
settings-page-downloads = Unduhan
settings-page-downloads-blurb = Cara berkas dinamai dalam kiriman Hoard: unduhan, zip, alat hoard, dan asisten AI. Berkas di pustaka tetap apa adanya.
settings-page-account = Akun
settings-page-account-blurb = Kata sandi Anda, orang lain yang dapat masuk, dan token akses untuk skrip dan program lain.
settings-page-auth = Autentikasi
settings-page-auth-blurb = Cara orang masuk: akun Hoard sendiri, direktori LDAP, Microsoft Active Directory, atau penyedia OAuth, berapa lama sesi berlangsung, dan grup mana mendapat peran apa.
settings-page-connection = Koneksi
settings-page-connection-blurb = Cara browser dan aplikasi menjangkau Hoard: alamat yang dikenalnya, dan HTTPS, yang diperlukan sebagian fitur browser.
settings-page-performance = Performa
settings-page-performance-blurb = Seberapa keras server bekerja, cara gambar mini dibuat dan disimpan, dan batas maksimum yang diterimanya.
settings-page-performance-blurb-desktop = Seberapa keras Hoard bekerja, cara gambar mini dibuat dan disimpan, dan batas maksimum yang diterimanya.
settings-page-issues = Masalah
settings-page-issues-blurb = Apa yang gagal saat membuka atau memproses berkas: arsip yang tidak bisa dibongkar, berkas yang tidak dapat dibaca, pekerjaan yang gagal. Coba lagi setelah penyebabnya diperbaiki, atau abaikan.
settings-page-maintenance = Pemeliharaan
settings-page-maintenance-blurb = Cadangkan, periksa kerusakan, dan rapikan. Masing-masing berjalan satu per satu, dan Anda dapat meninggalkan halaman ini selagi berjalan.
settings-page-experimental = Eksperimental
settings-page-experimental-blurb = Fitur yang masih dikerjakan, untuk dicoba sebelum aktif bagi semua orang.
experiments-what = Masing-masing nonaktif sampai Anda mengaktifkannya di sini, dan bisa berubah atau hilang sebelum aktif bagi semua orang. Yang Anda aktifkan hanya disimpan di browser ini.
experiments-none = Belum ada yang bisa dicoba saat ini.
experiment-far-copies = Salinan jauh di penjelajah mesh
experiment-far-copies-what = Model yang detail datang sebagai salinan lebih sederhana yang dibuat server saat itu juga, agar lebih banyak hasil pencarian tampil lebih cepat. Model yang dipilih dimuat penuh jika cukup kecil; yang lebih besar punya tombol untuk itu.
experiment-tile-spin = Putar ubin di bawah penunjuk
experiment-tile-spin-what = Diamkan penunjuk sebentar di ubin model atau material, lalu gerakkan melintang: model atau bolanya berputar mengikutinya.
news-vertex-colors-title = Model yang diwarnai per verteks menampilkan warnanya
news-vertex-colors-body = Model yang diwarnai lewat warna verteks (COLOR_0 pada glTF), seperti banyak model low-poly, kini menampilkan warnanya di thumbnail dan tampilan terukur, bukan bentuk putih, dan pencarian berdasarkan warna menemukannya. Thumbnail yang dibuat sebelumnya digambar ulang di latar belakang.
news-unreal-cache-title = Berkas cache Unreal tidak disertakan
news-unreal-cache-body = Paket Unreal sering membawa cache data siap pakai milik Unreal Editor (berkas .ddp), bergiga-giga byte yang dibuat ulang oleh Unreal dari paketnya. Hoard kini tidak menyertakannya di paket baru. Untuk menyimpannya, aktifkan Simpan berkas cache Unreal di Menambahkan paket.
news-motion-2d-title = Animasi 2D bergerak di petaknya
news-motion-2d-body = Saat thumbnail bergerak aktif, kerangka Spine dan DragonBones, animasi Lottie, file Aseprite, dan sprite sheet memutar loop pendek saat Anda menunjuk petaknya, seperti animasi 3D. Browser Anda merekam loop masing-masing saat Anda membukanya, atau seluruh paket dengan Buat gambar mini di browser ini.
news-kiwicat-options-title = Model Kiwicat menyimpan opsi impornya
news-kiwicat-options-body = Berkas opsi impor di samping model Kiwicat (crate.glb.import) kini ikut bersamanya dalam unduhan dan bundel. Detail model mencantumkan opsinya, dan ukurannya ditampilkan pada skala yang ditetapkannya. Folder yang dipantau mengambilnya pada pemindaian berikutnya; paket yang diunggah perlu diimpor lagi.
news-spine-skel-title = Putar file .skel dari Spine 4.2
news-spine-skel-body = Impor kerangka beserta atlas dan gambarnya. Buka detail kerangka untuk mengganti skin dan memutar animasi.
news-unknown-materials-title = Temukan model yang kehilangan materialnya
news-unknown-materials-body = Slot model yang materialnya tidak ditemukan Hoard, atau yang diisi pengekspor dengan pengganti seperti lambert1, kini digambar dengan kotak catur abu-abu, seperti Unreal menggambar slot kosong, bukan putih polos. Cari material:unknown untuk menemukan semuanya.
news-db-log-limit-title = Pustaka yang lebih cepat saat impor panjang
news-db-log-limit-body = Log basis data Hoard tidak lagi membengkak hingga gigabita saat Hoard sibuk, yang membuat setiap halaman lambat. Log dikosongkan begitu melewati ukuran yang dapat Anda atur di Kinerja.
news-workers-free-memory-title = Sisakan memori untuk pekerjaan lain
news-workers-free-memory-body = Hoard bisa memulai lebih banyak tugas sekaligus hanya selama masih ada memori tersisa. Di Kinerja, atur berapa banyak yang boleh berjalan dan berapa memori yang harus bebas untuk memulai setiap tugas setelah yang pertama: Hoard bekerja lebih banyak saat komputer menganggur dan menahan diri saat Anda memakainya.
news-cache-limit-title = Batas untuk cache Hoard
news-cache-limit-body = Cache Hoard, termasuk Unreal Editor, tetap di bawah batas yang Anda atur di Performa: 200 GB sebagai awal. Di batas itu, atau saat disk atau memori habis, Hoard berhenti memulai pekerjaan baru dan menyimpan semuanya di antrean, alih-alih menggagalkan paket demi paket. Konversi Unreal juga punya batasnya sendiri di sana, satu per satu sebagai awal.
news-songs-title = Lagu dalam beberapa bagian
news-songs-body = Musik yang datang sebagai intro, loop, versi instrumental, atau layer terpisah tampil sebagai satu lagu. Putar bagian-bagiannya tanpa jeda, biarkan loop terus berjalan, dan ganti versi di tengah lagu. Perbaiki yang keliru di detailnya, atau pilih suara dan kelompokkan sendiri.
news-unreal-materials-title = Model Unreal dengan materialnya sendiri
news-unreal-materials-body = Model yang diekspor dari paket Unreal menampilkan materialnya, di gambar mini dan di penampil 3D. Tiap bagian memakai materialnya sendiri, dengan daun yang terpotong rapi dan asap yang tembus pandang. Model yang sudah ada di pustaka Anda digambar ulang dengan sendirinya.
news-fab-licenses-title = Paket Fab yang menjelaskan dirinya sendiri
news-fab-licenses-body = Paket yang diunduh dengan JamFabSync mengambil nama, penjual, lisensi, halaman toko, dan tag dari entri Fab yang disimpan bersamanya. Tambahkan lagi foldernya setelah pembaruan dan isinya masuk ke paket yang sama. Dalam proyek yang tidak dibuat dengan Unreal, perintah “hoard credits” memperingatkan tentang paket yang lisensinya hanya untuk Unreal Engine.
news-tile-spin-title = { experiment-tile-spin }
news-tile-spin-body = { experiment-tile-spin-what }
settings-page-about = Tentang
settings-page-about-blurb = Apa itu Hoard, versi mana ini, dan karya orang lain yang menjadi bahannya.
settings-the-default = bawaan
settings-default-on = aktif
settings-default-off = mati
settings-default-auto = otomatis
settings-option-saved = { $name }: { $value }
settings-back-to-default = Kembali ke bawaan
settings-save = Simpan
settings-use = Pakai
settings-status-off = Mati

## SettingsPage.vue: Tampilan

settings-themes = Tema
settings-look-light = Terang
settings-look-dark = Gelap
settings-look-group =
    { $scheme ->
        [light] Tema terang
       *[dark] Tema gelap
    }
settings-preview =
    Menampilkan tema { $preview ->
        [light] terang
       *[dark] gelap
    } agar Anda dapat melihatnya. Anda memakai tema { $used ->
        [light] terang
       *[dark] gelap
    }{ $system ->
        [yes] { " " }(mengikuti sistem)
       *[other] { "" }
    }, dan tema itu kembali saat Anda meninggalkan halaman ini.
settings-preview-back =
    Kembali ke tema { $used ->
        [light] terang
       *[dark] gelap
    }
settings-look-hint = Beralih antara terang dan gelap (atau ikuti sistem) dari bilah atas.

## SettingsPage.vue: Alat

settings-blender-what = Mengonversi model .blend dan .abc ke glTF di latar belakang, agar mendapat gambar mini dan pratinjau 3D. Paket yang ditambahkan selagi fitur ini mati dikonversi setelah siap.
settings-blender-download = Memakai Blender yang terpasang, atau mengunduh Blender 4.5 LTS (sekitar 400 MB) dari mirror blender.org.
settings-ffmpeg-what = Meng-encode unduhan MP3, OGG, dan Opus, serta membaca audio yang tidak dapat didekode Hoard sendiri (AAC, M4A, WMA, …).
settings-ffmpeg-download = Memakai ffmpeg sistem dengan encoder yang sesuai, atau mengunduh build statis (sekitar 80 MB).
settings-tool-reset = { $tool }: kembali ke bawaan
settings-tool-no-download = Memakai { $tool } yang terpasang. Tidak ada build yang dapat diunduh untuk mesin ini, jadi pasang atau berikan path-nya.
settings-tool-path = Path program { $tool }
settings-mode-off = Mati
settings-mode-auto = Otomatis
settings-mode-path = Program ini
settings-tool-looking = Mencari…
settings-tool-downloading = Mengunduh… kemajuannya ada di indikator aktivitas
settings-tool-ready = Siap: { $detail }
settings-soundfont = SoundFont MIDI
settings-soundfont-what = Instrumen yang dipakai untuk memutar dan mengonversi berkas MIDI.
settings-soundfont-file = Berkas SoundFont
settings-soundfont-placeholder = Ditemukan di server, atau bawaan
settings-soundfont-placeholder-desktop = Ditemukan di komputer ini, atau bawaan
settings-soundfont-default = ditemukan di server, atau bawaan
settings-soundfont-default-desktop = ditemukan di komputer ini, atau bawaan
settings-soundfont-send = Pilih file…
settings-soundfont-sent = MIDI kini dimainkan dengan { $name }

## SettingsPage.vue: Pencarian gambar

settings-clip-heading = Cari berdasarkan isi gambar
settings-clip-reset = Pencarian gambar: kembali ke bawaan
settings-clip-saved-on = Pencarian gambar: aktif
settings-clip-saved-off = Pencarian gambar: mati
settings-clip-what = Ketik apa yang Anda cari (“mossy rock”, “sci-fi door”, “wooden barrel”) dan gambar yang menampilkannya muncul di samping nama yang mengandung kata-kata itu. “Lainnya yang mirip ini” menemukan hal yang sejenis, bukan hanya yang warnanya sama.
settings-clip-toggle = Aktifkan pencarian gambar
settings-clip-hint = Memakai model SigLIP 2 dari Google, dijalankan di prosesor server ini: tidak ada yang keluar dari server. Mengaktifkannya akan mengunduh model ({ $size } MB) dari Hugging Face, lalu mempelajari setiap gambar di latar belakang dengan prioritas rendah. Butuh memori 350 sampai 750 MB selagi bekerja atau saat seseorang mencari. Mematikannya akan menghapus model dan menyimpan apa yang sudah dipelajari, untuk lain kali.
settings-clip-hint-desktop = Memakai model SigLIP 2 dari Google, dijalankan di prosesor komputer ini: tidak ada yang keluar dari komputer. Mengaktifkannya akan mengunduh model ({ $size } MB) dari Hugging Face, lalu mempelajari setiap gambar di latar belakang dengan prioritas rendah. Butuh memori 350 sampai 750 MB selagi bekerja atau saat Anda mencari. Mematikannya akan menghapus model dan menyimpan apa yang sudah dipelajari, untuk lain kali.
settings-clip-looking = Mencari model…
settings-clip-downloading = Mengunduh model… kemajuannya ada di indikator aktivitas
settings-clip-ready-empty = Siap. Gambar dipelajari saat paket ditambahkan.
settings-clip-ready-all =
    { $count ->
       *[other] Siap: mengenal semua { $count } gambar
    }
settings-clip-learning = Siap: mempelajari gambar, { $done } dari { $total } sejauh ini
settings-clip-relearning = Sampai model baru mempelajari setiap gambar, pencarian memakai apa yang dipelajari model lama.
settings-clip-unavailable = Tidak dapat mengambil model: { $detail }. Mencoba lagi setiap jam.
settings-clip-where = Berjalan di
settings-clip-here = Server ini: tidak ada yang keluar darinya
settings-clip-here-desktop = Komputer ini: tidak ada yang keluar darinya
settings-clip-hosted = Layanan yang di-hosting
settings-clip-hosted-warning = Gambar keluar dari server ini. Thumbnail setiap gambar di pustaka, dan kata-kata setiap pencarian gambar, dikirim ke { $service }, yang mengenakan biaya untuknya dan menyimpannya sesuai ketentuannya.
settings-clip-hosted-warning-desktop = Gambar keluar dari komputer ini. Thumbnail setiap gambar di pustaka, dan kata-kata setiap pencarian gambar, dikirim ke { $service }, yang mengenakan biaya untuknya dan menyimpannya sesuai ketentuannya.
settings-clip-hosted-hint = Tidak ada yang diunduh atau dijalankan di sini: layanan mempelajari setiap gambar, per kelompok. Layanan atau model lain mempelajari semuanya lagi, dan apa yang dipelajari masing-masing disimpan, untuk beralih kembali.
settings-clip-saved-here = Pencarian gambar: berjalan di server ini
settings-clip-saved-here-desktop = Pencarian gambar: berjalan di komputer ini
settings-clip-saved-hosted = Pencarian gambar: berjalan di { $service }
settings-clip-hosted-unavailable = Tidak dapat menggunakan { $service }: { $detail }. Mencoba lagi setiap jam.
settings-clap-heading = Cari berdasarkan bunyi suara
settings-clap-reset = Pencarian suara: kembali ke bawaan
settings-clap-saved-on = Pencarian suara: aktif
settings-clap-saved-off = Pencarian suara: mati
settings-clap-what = Ketik apa yang Anda cari (“distant thunder”, “glassy UI blip”, “footsteps on gravel”) dan suara yang terdengar seperti itu muncul di samping nama yang mengandung kata-kata itu.
settings-clap-toggle = Aktifkan pencarian suara
settings-clap-hint = Memakai model CLAP dari LAION, dijalankan di prosesor server ini: tidak ada yang keluar dari server. Mengaktifkannya akan mengunduh model ({ $size } MB) dari Hugging Face, lalu mendengarkan bagian awal setiap suara di latar belakang dengan prioritas rendah. Butuh memori hingga sekitar 1 GB selagi bekerja atau saat seseorang mencari. Mematikannya akan menghapus model dan menyimpan apa yang sudah dipelajari, untuk lain kali.
settings-clap-hint-desktop = Memakai model CLAP dari LAION, dijalankan di prosesor komputer ini: tidak ada yang keluar dari komputer. Mengaktifkannya akan mengunduh model ({ $size } MB) dari Hugging Face, lalu mendengarkan bagian awal setiap suara di latar belakang dengan prioritas rendah. Butuh memori hingga sekitar 1 GB selagi bekerja atau saat Anda mencari. Mematikannya akan menghapus model dan menyimpan apa yang sudah dipelajari, untuk lain kali.
settings-clap-ready-empty = Siap. Suara dipelajari saat paket ditambahkan.
settings-clap-ready-all =
    { $count ->
       *[other] Siap: mengenal semua { $count } suara
    }
settings-clap-learning = Siap: mempelajari suara, { $done } dari { $total } sejauh ini

## SettingsPage.vue: Penandaan AI

settings-ai-service = Layanan
settings-ai-off = Mati
settings-ai-off-hint = Paket diberi tag hanya dengan aturan bawaan.
settings-ai-local = Model lokal
settings-ai-local-hint = Layanan llm di berkas compose Hoard (atau cargo xtask llm). Unduh model di bawah; model berjalan di mesin ini dan tidak ada yang keluar darinya.
settings-ai-chatgpt = Langganan ChatGPT
settings-ai-chatgpt-hint = Memakai langganan ChatGPT Go, Plus, Pro, atau Business Anda, bukan kunci API.
settings-ai-openrouter-hint = Satu kunci untuk ratusan model yang di-hosting, sebagian gratis. Model yang menerima gambar ditandai.
settings-ai-openai-hint = Di-hosting oleh OpenAI.
settings-ai-anthropic-hint = Di-hosting oleh Anthropic, melalui endpoint yang kompatibel dengan OpenAI.
settings-ai-gemini-hint = Di-hosting oleh Google, melalui endpoint yang kompatibel dengan OpenAI.
settings-ai-ollama-hint = Server Ollama yang Anda jalankan. Ubah alamatnya jika bukan container bernama ollama.
settings-ai-custom = Lainnya (kompatibel dengan OpenAI)
settings-ai-custom-hint = Apa pun yang memakai API chat OpenAI: LM Studio, vLLM, llama.cpp, LiteLLM, …
settings-ai-connecting = Menghubungkan…
settings-ai-connected = Terhubung · { $count } model
settings-ai-connected-none = Terhubung, tetapi tidak ada model yang tercantum; ketik nama modelnya
settings-chatgpt-connected-none = Terhubung; ketik nama modelnya
settings-ai-takes-images = menerima gambar
settings-ai-saved = Penandaan AI: { $service }
settings-ai-saved-off = Penandaan AI mati
settings-ai-reset = Penandaan AI: kembali ke bawaan
settings-ai-on = Aktif: { $service } · { $model }
settings-ai-url = Alamat
settings-ai-key = Kunci API
settings-ai-key-saved = Tersimpan (ketik untuk mengganti)
settings-ai-key-paste = Tempel kunci Anda
settings-ai-key-optional = Tidak ada (opsional)
settings-ai-key-remove = Hapus
settings-ai-get-key = Dapatkan kunci
settings-ai-model = Model
settings-ai-model-pick = Pilih atau ketik model
settings-ai-model-name = Nama model
settings-ai-refresh = Muat ulang
settings-ai-connect = Hubungkan
settings-ai-need-key = Tambahkan kunci API untuk melihat modelnya
settings-ai-vision = Kirim juga gambar mini (memerlukan model yang menerima gambar)
settings-ai-batch = Per permintaan
settings-ai-batch-unit = aset (lebih sedikit untuk model lokal kecil, lebih banyak untuk model besar yang di-hosting)

## SettingsPage.vue: Masuk ChatGPT

settings-chatgpt-account = Akun
settings-chatgpt-checking = Memeriksa…
settings-chatgpt-status-as = Masuk sebagai { $email }
settings-chatgpt-status = Sudah masuk
settings-chatgpt-signed-in-as = Masuk ke ChatGPT sebagai { $email }
settings-chatgpt-signed-in = Sudah masuk ke ChatGPT
settings-chatgpt-signed-out = Sudah keluar dari ChatGPT
settings-chatgpt-continue = Lanjutkan dengan ChatGPT
settings-chatgpt-sign-out = Keluar
settings-chatgpt-sign-out-title = Keluar dari ChatGPT?
settings-chatgpt-sign-out-in-use = Penandaan AI memakai langganan ChatGPT Anda, jadi akan berhenti sampai Anda masuk lagi atau memilih layanan lain.
settings-chatgpt-sign-out-body = Hoard melupakan proses masuk dan meminta OpenAI mengakhirinya.
settings-chatgpt-manage = Kelola pemakaian
settings-chatgpt-finish-before = Selesaikan proses masuk di jendela yang terbuka (
settings-chatgpt-finish-link = buka lagi
settings-chatgpt-finish-middle = ). Jika berakhir di halaman yang tidak termuat, di alamat yang diawali{ " " }
settings-chatgpt-finish-after = , salin alamat itu dan tempel di sini:
settings-chatgpt-paste = Alamat tempat proses masuk berakhir
settings-chatgpt-finish = Selesai
settings-chatgpt-usage = Permintaan pemberian tag dihitung dalam pemakaian langganan ChatGPT Anda. Kelola pemakaian menampilkan apa yang sudah dipakai Hoard dan memungkinkan Anda membatasinya. Untuk memutuskan Hoard dari ChatGPT itu sendiri, buka Settings → Security and login → Sign in with ChatGPT di chatgpt.com.

## SettingsPage.vue: Model lokal

settings-local-downloading-progress = Mengunduh { $percent }% · { $done } dari { $total }
settings-local-downloading = Mengunduh…
settings-local-incomplete = Unduhan berhenti
settings-local-failed = Gagal dimulai terakhir kali
settings-local-in-use-running = Dipakai · berjalan
settings-local-in-use = Dipakai
settings-local-starting = Memulai…
settings-local-running = Berjalan
settings-local-ready-images = Siap · menerima gambar
settings-local-ready-text = Siap · hanya teks
settings-local-delete-title = Hapus { $name }?
settings-local-delete-in-use = Penandaan AI memakai model ini, jadi akan berhenti sampai Anda memilih model lain. Berkasnya dihapus dari server model.
settings-local-delete-downloading = Unduhan berhenti dan bagian yang sudah terunduh dihapus.
settings-local-delete-body = Berkasnya dihapus dari server model. Anda dapat mengunduhnya lagi nanti.
settings-local-delete = Hapus
settings-local-deleting = Menghapus…
settings-local-cancel = Batal
settings-local-resume = Lanjutkan
settings-local-download = Unduh
settings-local-start-before = Jalankan dengan{ " " }
settings-local-start-or = { " " }(atau{ " " }
settings-local-start-developing = { " " }saat pengembangan), lalu{ " " }
settings-local-start-retry = coba lagi
settings-local-start-after = . Server yang hanya menjalankan satu model juga bisa: berikan nama modelnya di bawah.
settings-local-list = Di server model
settings-local-none = Belum ada yang diunduh. Pilih salah satu di bawah; model disimpan di server, dan Anda dapat beralih kapan saja.
settings-local-catalog = Model untuk diunduh
settings-local-size = { $size } GB · { $license }
settings-local-other = Model lain dari Hugging Face
settings-local-other-placeholder = Lainnya dari Hugging Face: owner/name-GGUF:Q4_K_M

## SettingsPage.vue: Menambahkan paket

settings-store-pages = Halaman toko
settings-store-pages-what = Paket baru dicari di toko di latar belakang, agar mendapat halaman toko, penjual, dan lisensinya.
settings-store-lookup = Cari halaman toko secara otomatis
settings-unreal = Paket Unreal
settings-unreal-reset = Paket Unreal: kembali ke bawaan
settings-unreal-what = Apa yang dilakukan dengan berkas .uasset.
settings-keep-unreal-cache = Simpan berkas cache Unreal (.ddp)
settings-conv = Aturan konversi
settings-conv-what = Konversi berkas yang disimpan Hoard ke satu format, misalnya semua OBJ dan FBX ke GLB, agar seluruh pustaka seragam. Berkas hasil konversi menggantikan berkas asli, dengan nama, tag, koleksi, dan tautannya. Berkas di folder pantauan tidak pernah diubah.
# A checkbox that turns one conversion rule on or off.
settings-conv-rule-on = Aktif
settings-conv-to = Konversi ke
# Heading over the file formats a rule converts.
settings-conv-from = Dari
settings-conv-remove = Hapus
settings-conv-remove-label = Hapus aturan { $n }
settings-conv-taken = Aturan lain sudah mengonversi format ini
settings-conv-upright = Tegakkan model saat dikonversi (Y ke atas, menghadap +Z), seperti cara model paket ditampilkan
settings-conv-flac-what = Suaranya tetap sama persis, dalam sekitar setengah ruang, dan semua hal lain dalam WAV (titik loop, penanda cue, tag) disimpan di dalam FLAC, sehingga WAV bisa dikembalikan persis seperti semula kapan saja. WAV dengan sampel floating-point atau 32-bit tetap menjadi WAV.
settings-conv-add = Tambah aturan
# Before a number of days: "Keep originals for [30] days".
settings-conv-keep = Simpan berkas asli selama
settings-conv-keep-days =
    { $count ->
       *[other] hari
    }
settings-conv-keep-what = Sampai saat itu, halaman berkas hasil konversi dapat mengembalikan berkas asli. Tekstur tidak disalin ke dalam model hasil konversi: model merujuk ke berkas gambar di sebelahnya. Berkas .mtl atau .bin milik model tetap ada.
settings-conv-save = Simpan aturan
settings-conv-revert = Urungkan perubahan
settings-conv-existing = Konversi berkas yang sudah ada di pustaka
settings-conv-saved = Aturan konversi disimpan. Aturan ini berlaku untuk paket yang ditambahkan mulai sekarang.
settings-conv-converting =
    { $count ->
       *[other] Mengonversi { $count } berkas di latar belakang
    }
settings-conv-nothing = Tidak ada yang perlu dikonversi di pustaka.
settings-conv-ask-title =
    { $count ->
       *[other] Konversi { $count } berkas yang sudah ada di pustaka?
    }
settings-conv-ask-body =
    { $packs ->
       *[other] Berkas tersebut ada di { $packs } paket.
    } Setiap berkas asli disimpan selama { $days } hari, dan sampai saat itu dapat dikembalikan dari halamannya.
settings-conv-ask-busy =
    { $count ->
       *[other] { $count } berkas ada di paket yang masih ditambahkan; berkas tersebut dikonversi setelah penambahannya selesai.
    }
settings-conv-ask-list = Berkas yang akan dikonversi
settings-conv-ask-more = …dan { $count } lagi
settings-conv-ask-skipped = Dibiarkan seperti semula:
settings-conv-skip-watched =
    { $count ->
       *[other] { $count } berkas di folder pantauan
    }
settings-conv-skip-unity =
    { $count ->
       *[other] { $count } berkas yang dikenal proyek Unity dari namanya
    }
settings-conv-skip-used =
    { $count ->
       *[other] { $count } berkas yang disebut namanya oleh adegan atau berkas lain
    }
settings-conv-skip-beside =
    { $count ->
       *[other] { $count } berkas yang salinan hasil konversinya sudah ada di paketnya
    }
settings-conv-skip-blender =
    { $count ->
       *[other] { $count } berkas yang belum dibaca Blender (Pengaturan → Alat)
    }
settings-conv-ask-new = Simpan, hanya paket baru
settings-conv-ask-save-convert =
    { $count ->
       *[other] Simpan dan konversi { $count } berkas
    }
settings-conv-ask-convert =
    { $count ->
       *[other] Konversi { $count } berkas
    }
settings-unreal-off = Biarkan apa adanya
settings-unreal-off-hint = Konversi dari halaman paket kapan pun Anda mau.
settings-unreal-keep = Konversi, simpan aslinya
settings-unreal-keep-hint = Tekstur, suara, dan material dikeluarkan dalam format umum; .uasset juga tetap ada.
settings-unreal-replace = Konversi, buang aslinya
settings-unreal-replace-hint = Menghemat ruang setelah isinya dikeluarkan. Mesh tetap menunggu pekerja Unreal.

## SettingsPage.vue: Unduhan

settings-tn = Nama tekstur
settings-tn-saved = Nama tekstur disimpan
settings-tn-reset = Nama tekstur: kembali ke bawaan
settings-tn-what = Map dari sebuah material dikirim dengan nama material dan kegunaan tiap map, apa pun nama berkasnya: Rock_Normal.png, bukan rock_moss_xeokah0_raw_8K_Normal.png. Berkas di pustaka tidak disentuh, dan map yang disebutkan namanya oleh model atau MTL yang dikirim bersamanya tetap memakai nama itu, agar model tetap menemukannya.
settings-tn-toggle = Namai map tekstur sesuai materialnya
settings-tn-style = Gaya
settings-tn-style-group = Gaya penamaan
settings-tn-descriptive = Deskriptif
settings-tn-short = Pendek
settings-tn-custom = Buatan sendiri
settings-tn-pattern = Pola
settings-tn-hint-name = { " " }nama material,{ " " }
settings-tn-hint-map = { " " }kegunaan map,{ " " }
settings-tn-hint-size = { " " }ukurannya jika set tersedia dalam lebih dari satu ukuran (ditambahkan di akhir jika pola tidak menyertakannya).
settings-tn-example = Contoh
settings-tn-suffixes = Akhiran untuk tiap jenis map
settings-tn-slots = Dalam unduhan GLB, tekstur yang dikemas di dalam model tanpa berkas sendiri dinamai menurut material dan slot yang diisinya, dan slot ini juga punya akhiran:
settings-tn-endings = Akhir nama buatan sendiri
settings-tn-endings-what = Tekstur yang bukan salah satu map dari sebuah material tetap memakai namanya sendiri, kecuali namanya berakhir dengan salah satu dari ini: _diff → _BC mengirim rock_diff.png sebagai rock_BC.png. Kosongkan yang kedua untuk membuang akhir nama itu.
settings-tn-ending-from = Akhir nama
settings-tn-ending-from-example = _diff
settings-tn-ending-to = Ganti dengan
settings-tn-ending-to-example = _BC
settings-tn-ending-add = Tambahkan akhir nama
settings-tn-ending-remove = Hapus
settings-tn-ending-remove-label = Hapus { $ending }

## SettingsPage.vue: Umum dan Koneksi

settings-name = Nama
settings-name-what = Nama server ini di bilah atas, tab browser, dan halaman masuk, agar jika ada lebih dari satu Hoard Anda dapat membedakannya.
settings-name-what-desktop = Nama pustaka ini di bilah atas.
settings-address = Alamat
settings-address-what = Alamat yang dipakai orang dan aplikasi untuk menjangkau Hoard, jika bukan alamat yang sedang dibuka browser ini: alamat reverse proxy, tunnel, atau nama tailnet, seperti https://hoard.example.com. Tautan yang dibagikan Hoard (ke Claude dan aplikasi lain, saat masuk, di sertifikatnya) memakai alamat ini.
settings-public-url = Alamat publik
settings-public-url-placeholder = Dari alamat browser (mis. https://hoard.example.com)
settings-public-url-default = dari alamat browser

## ProfilerPanel.vue: profiler di bagian atas Pengaturan → Performa

profiler = Profiler
profiler-what = Apa yang dikerjakan Hoard selama sepuluh menit terakhir, diperbarui setiap dua detik selagi Anda melihat. Hanya disimpan di memori dan dimulai lagi dari awal saat Hoard dimulai ulang.
profiler-starting = Pembacaan pertama tiba sebentar lagi.
profiler-failed = Tidak dapat membaca profiler: { $error }
profiler-cpu = Penggunaan prosesor
profiler-cpu-hoard = Hoard
profiler-cpu-machine = Seluruh mesin
profiler-cpu-summary = Hoard memakai { $hoard } dari prosesor, dan seluruh mesin { $machine }.
profiler-ram = RAM
profiler-ram-peak = Puncak
profiler-ram-of = { $used } dari { $total }
profiler-ram-summary = Hoard memakai { $hoard } RAM, dan paling banyak { $peak } dalam sepuluh menit terakhir.
profiler-serving = Permintaan yang sedang berjalan
profiler-working = Sedang mengerjakan
profiler-working-none = Tidak ada yang berjalan di latar belakang.
profiler-working-more =
    { $count ->
       *[other] Dan { $count } lagi.
    }
profiler-requests = Waktu melayani permintaan
profiler-requests-what = Setiap batang adalah sepuluh detik permintaan, dengan waktunya dibagi menurut ke mana waktu itu terpakai.
profiler-part-db = Basis data
profiler-part-db-title = Menunggu basis data dan menjalankan kuerinya
profiler-part-disk = Disk
profiler-part-disk-title = Membaca berkas tersimpan, dan memampatkan apa yang dikirim
profiler-part-send = Mengirim
profiler-part-send-title = Menunggu selagi jaringan menerima apa yang dikirim
profiler-part-other = Lainnya
profiler-part-other-title = Menyusun jawaban
profiler-request-count =
    { $count ->
       *[other] { $count } permintaan
    }
profiler-requests-none = Tidak ada permintaan dalam sepuluh menit terakhir.
profiler-slowest = Paling lambat: { $route }, { $time }
profiler-routes = Per rute
profiler-route = Rute
profiler-count = Permintaan
profiler-average = Rata-rata
profiler-p95 = 5% paling lambat
profiler-split = Ke mana waktunya terpakai
profiler-sent = Terkirim
profiler-portal = berkas antarmuka itu sendiri

## SettingsPage.vue: Performa

settings-render = Gambar mini 3D
settings-render-toggle = Render gambar mini untuk model 3D
settings-gpu-on = Di GPU: { $renderer }
settings-gpu-software = GPU tidak ditemukan, jadi memakai software ({ $renderer })
settings-gpu-none = GPU atau perender software tidak ditemukan, jadi model tidak mendapat gambar mini
settings-thumbs = Gambar mini
settings-thumbs-what = Disimpan sebagai WebP, terkompresi atau persis, mana yang lebih kecil. Gambar kecil yang apa adanya sudah lebih kecil menjadi gambar mininya sendiri. Perubahan di sini membuat ulang gambar mini yang sudah ada di latar belakang.
settings-previews-size = Pratinjau: { $size }
settings-thumbs-saved = Gambar mini: { $quality }
settings-thumbs-size = Ukuran
settings-thumbs-size-option = { $px } px
settings-thumbs-quality = Kualitas { $quality }.
settings-thumbs-small = Lebih kecil
settings-thumbs-small-hint = Cukup di kisi; sedikit buram dari dekat.
settings-thumbs-balanced = Seimbang
settings-thumbs-balanced-hint = Sulit dibedakan dari aslinya pada ukuran gambar mini.
settings-thumbs-sharp = Lebih tajam
settings-thumbs-sharp-hint = Sekitar dua kali ukuran Seimbang.
settings-motion-thumbs = Thumbnail bergerak untuk animasi
settings-motion-thumbs-what = Setiap animasi juga mendapat film pendek berulang yang diputar saat Anda menunjuk ubinnya. Masing-masing sekitar 40 KB dan perlu waktu untuk dibuat di pustaka besar. Mematikan ini akan menghapusnya.
settings-motion-fps = Laju bingkai
settings-motion-fps-option = { $fps } fps
settings-motion-fps-what = Animasi yang lebih halus butuh waktu lebih lama dan ruang lebih banyak: sekitar dua kali lipat pada 24 fps dibanding 12, dan lebih banyak lagi pada 30. Mengubahnya akan membuat ulang semuanya.
settings-limits = Kerja dan batas
settings-limits-what = Masing-masing tersimpan saat Anda meninggalkan kolom atau menekan Enter. Ukuran memakai satuan: 100 GB, 512 MB, 1.5 TB; angka tanpa satuan berarti GB.
settings-workers = Pekerja latar belakang
settings-workers-unit = pekerjaan sekaligus (memasukkan, memberi tag, konversi)
settings-unreal-workers = Konversi Unreal
settings-unreal-workers-unit = sekaligus, dari jumlah pekerja (masing-masing memakai jauh lebih banyak memori dan disk)
settings-workers-free-memory = Lebih dari satu tugas
settings-workers-free-memory-off = Mulai sebanyak yang diatur di atas
settings-workers-free-memory-on = Mulai tugas lain hanya saat memori masih bebas
settings-workers-free-memory-unit = % memori bebas untuk memulai setiap tugas setelah yang pertama
settings-workers-free-memory-what = Menyisakan ruang untuk pekerjaan lain di komputer yang sama: jika memori bebas kurang dari ini, Hoard menunggu satu tugas selesai sebelum memulai yang lain. Satu tugas selalu berjalan.
settings-max-upload = Unggahan terbesar
settings-max-upload-unit = per berkas
settings-max-expand = Paket terbesar
settings-max-expand-unit = setelah dibongkar
settings-conversion-cache = Unduhan hasil konversi
settings-conversion-cache-unit-now = disimpan paling banyak, kini { $size }; yang paling lama tidak dipakai dibuang lebih dulu
settings-conversion-cache-unit = disimpan paling banyak; yang paling lama tidak dipakai dibuang lebih dulu
settings-cache-limit = Batas cache
settings-cache-limit-unit = paling banyak, termasuk Unreal Editor
settings-cache-limit-what = Cache adalah semua yang disimpan Hoard selain pustaka Anda dan basis datanya: thumbnail dan pratinjau, impor yang sedang dibongkar, ruang kerja konversi, serta program dan model yang diunduhnya, termasuk Unreal Editor. Di batas itu, pekerjaan baru menunggu, dan pekerjaan yang sedang berjalan berhenti lalu kembali ke antrean. Pekerjaan juga berhenti saat disk yang ditulisi Hoard hampir penuh.
settings-db-log-limit = Log basis data
settings-db-log-limit-unit = dikosongkan saat sebesar ini; 0 tidak pernah
settings-db-log-limit-what = Hoard menulis setiap perubahan lebih dulu ke log di samping basis data, lalu memindahkannya ke dalam. Selama tugas dan halaman terus membaca, log tidak bisa mulai dari awal, jadi membengkak hingga gigabita dan setiap pembacaan melambat. Di atas ukuran ini Hoard mengosongkannya, menahan penulisan paling lama satu detik.
settings-cache-limit-now = { $used } terpakai sekarang ({ $pct }%): Unreal Editor { $unreal }, pekerjaan berjalan { $work }, pratinjau { $previews }, alat dan model { $tools }
settings-cache-full = Cache sudah di batasnya, jadi pekerjaan latar belakang menunggu. Naikkan batasnya, atau kosongkan ruang.

## SettingsPage.vue: Pemeliharaan

settings-updates = Pembaruan
settings-version = Ini Hoard { $version }.
settings-update-check = Periksa GitHub sekali sehari untuk rilis baru
settings-desktop-updates = Hoard mencari rilis baru setiap kali dimulai, mengunduhnya di latar belakang, dan memasangnya saat kamu keluar.
settings-backups = Cadangan terjadwal
settings-backups-what = Database mencadangkan dirinya sendiri; setiap cadangan muncul di riwayat di bawah.
settings-backup-every = Cadangkan
settings-backup-off = Tidak pernah
settings-backup-daily = Setiap hari
settings-backup-weekly = Setiap minggu
settings-backup-keep = Simpan
settings-backup-keep-unit = cadangan terjadwal terbaru
settings-backup-copy-to = Salin juga ke
settings-backup-copy-to-none = Tidak ada folder lain
settings-backups-kept = Setiap cadangan masuk ke folder cadangan sebagai hoard-auto-…db, dan ke folder lain (disk lain, atau folder yang dicadangkan aplikasi sinkronisasi) bila ada, ditulis dengan jalur lengkapnya di server. Hanya cadangan terjadwal yang lebih lama yang dihapus; yang dibuat manual tetap ada.
about-what = Hoard menyimpan aset game (model, tekstur, suara, musik, sprite, dan lainnya) dalam satu pustaka yang dapat Anda cari, pratinjau, dan ambil isinya, dibagikan dengan semua orang yang Anda beri akses.
about-version = Versi
about-edition = Edisi
about-edition-server = Server
about-edition-desktop = Aplikasi desktop
about-edition-steam = Aplikasi desktop dari Steam
about-made-by = Dibuat oleh
about-source = Kode sumber di GitHub
about-issues = Laporkan masalah
about-discord = Ngobrol dengan kami di Discord
about-steam = Hoard di Steam
about-license = Lisensi
about-license-what = Hoard bersifat sumber terbuka dengan lisensi MIT No Attribution: gunakan, ubah, dan bagikan sesuka Anda.
about-downloaded = Diunduh saat diperlukan
about-downloaded-what = Hoard tidak menyertakan ini. Masing-masing diunduh saat pertama kali diperlukan, dan masing-masing memiliki lisensinya sendiri.
about-blender = Mengonversi model 3D dan membuat gambar mininya.
about-ffmpeg = Mengonversi suara dan video dan membuat pratinjaunya.
about-siglip = Menemukan gambar berdasarkan isinya.
about-clap = Menemukan suara berdasarkan bunyinya.
about-models = Model yang Anda pilih untuk server AI lokal tunduk pada lisensi pembuatnya.
about-built-with = Dibuat dengan
about-built-with-what = Pustaka sumber terbuka yang menjadi bahan Hoard, beserta lisensinya.
about-steamworks = Versi Steam juga menyertakan Steamworks SDK, © Valve Corporation.
about-licenses-loading = Memuat daftar…
about-licenses-failed = Daftar tidak dapat dimuat.
about-filter = Saring menurut nama atau lisensi
about-count = { $shown } dari { $total }
about-no-license = Tidak ada lisensi
about-report = Laporkan masalah…
report-title = Laporkan masalah
report-what = Inilah yang dibutuhkan issue di GitHub agar masalahnya bisa diselidiki. Tidak ada yang pribadi di dalamnya: token akses, kata sandi, kunci, alamat email, dan nama Anda di jalur folder dihapus. Baca dulu sebelum mengirimnya.
report-loading = Mengumpulkan laporan…
report-failed = Laporan tidak dapat dikumpulkan: { $error }
report-log = Yang baru-baru ini dicatat server
report-copy = Salin
report-copied = Laporan disalin.
report-github = Buka issue di GitHub
report-github-hint = Issue baru diisi dengan ini. Jika log terlalu panjang untuk itu, hanya baris terakhirnya yang dimasukkan; Salin berisi semuanya.
report-close = Tutup

## Jenis aset (api.ts)

api-kind-texture = Tekstur
api-kind-vector = Seni vektor
api-kind-sheet = Lembar sprite
api-kind-audio = Audio
api-kind-model = Model
api-kind-animation = Animasi
api-kind-font = Font
api-kind-shader = Shader
api-kind-material = Material
api-kind-video = Video
api-kind-document = Dokumen
api-kind-data = Data
api-kind-other = Lainnya
api-kind-texture-name = tekstur
api-kind-vector-name = seni vektor
api-kind-sheet-name = lembar sprite
api-kind-audio-name = audio
api-kind-model-name = model
api-kind-animation-name = animasi
api-kind-font-name = font
api-kind-shader-name = shader
api-kind-material-name = material
api-kind-video-name = video
api-kind-document-name = dokumen
api-kind-data-name = data
api-kind-other-name = lainnya

## Notifikasi, dialog, dan pemuatan (ui.ts, UiLayer.vue, lazy.ts)

news-button = { $count } baru
news-button-title =
    { $count ->
       *[other] { $count } hal baru di Hoard
    }
news-pip =
    { $count ->
        [1] Baru di Hoard
       *[other] { $count } hal baru di sini
    }
news-title = Baru di Hoard
news-to-find =
    { $count ->
       *[other] { $count } menunggu ditemukan
    }
news-close = Tutup
news-got-it = Mengerti
news-take-me = Bawa saya ke sana
news-look-again = Lihat lagi
news-none = Tidak ada hal baru untuk saat ini.
news-seen-lately = Dilihat baru-baru ini
news-stop-pointing = Berhenti menandai hal baru
news-point-out = Tandai hal baru lagi
news-mark-all = Tandai semua sudah dilihat
news-marked-seen =
    { $count ->
       *[other] { $count } hal ditandai sudah dilihat
    }
news-explorer-far-title = Penjelajah mesh melihat lebih jauh
news-explorer-far-body = Model tampil sebagai gambar mini hingga sejauh 100 m. Ukuran asli menata baris agar setiap model menempati petak lantai sebanyak yang dibutuhkannya, dan menyeret untuk melihat sekeliling mengunci mouse, seperti dalam game.
news-experiments-title = Coba fitur lebih awal
news-experiments-body = Pengaturan › Eksperimental berisi fitur yang masih dikerjakan, masing-masing nonaktif sampai Anda mengaktifkannya di browser Anda. Yang pertama: salinan jauh di penjelajah mesh.
news-pack-covers-title = Paket menampilkan gambarnya sendiri
news-pack-covers-body = Paket yang disertai pratinjau atau tangkapan layar memakainya sebagai sampul dan berganti dari satu ke yang berikutnya saat penunjuk berada di atasnya di daftar paket, juga di panelnya.
news-models-read-title = Lebih banyak format 3D, tanpa Blender
news-models-read-body = Model Collada, X3D, VRML, OFF, dan VRM, animasi BVH, serta Gaussian splat kini mendapat gambar mini, fakta, dan penampil 3D tanpa Blender, dan bisa diunduh sebagai GLB.
news-mesh-explorer-title = Terbang di antara model hasil pencarian
news-mesh-explorer-body = Tombol kubus di atas hasil pencarian yang berisi model 3D membuka penjelajah mesh: semua model yang ditemukan, dijajarkan dalam baris di lantai tanpa ujung untuk dijelajahi sambil terbang.
news-tag-lookalikes-title = Gabungkan tag yang mirip
news-tag-lookalikes-body = Tag yang tampaknya sama, seperti bentuk jamak, kata yang disambung, huruf yang hilang, atau kata polos dan kembarannya yang memakai namespace, didaftarkan untuk digabung atau ditandai berbeda.
news-mcp-everything-title = Aplikasi AI bisa melakukan apa yang Anda bisa
news-mcp-everything-body = Claude dan aplikasi AI lain yang terhubung lewat MCP kini bisa melakukan apa saja yang dilakukan aplikasi web Hoard, dengan izin yang persis sama dengan akun atau token yang mereka pakai untuk masuk.
news-themes-title = Sepuluh tema terang dan sepuluh tema gelap
news-themes-body = Langit, Mint, Aprikot, dan Lemon bergabung dengan tema terang, sedangkan Tengah Malam, Laguna, dan Neon dengan tema gelap, dan tampilan baru menyebar dari ubin yang Anda pilih.
news-tiles-move-title = Ubin yang terus bergerak
news-tiles-move-body = Animasi dan gambar bergerak di ubin pustaka dapat diputar terus-menerus, tidak hanya di bawah penunjuk.
news-motion-trails-title = Jejak gerak pada animasi
news-motion-trails-body = Gambar mini animasi menggambar jalur yang ditempuh karakternya, dengan titik di posisinya saat ini.
news-tags-under-title = Tag menemukan semua yang ada di bawahnya
news-tags-under-body = Mengetik tag di kotak pencarian juga menemukan semua yang ada di bawahnya, tanda minus di depannya mengecualikan semua itu, dan panel aset menampilkan tag yang lebih luas tempat tagnya sendiri berada.
news-motion-fps-title = Laju bingkai untuk gambar mini bergerak
news-motion-fps-body = Gambar mini animasi kini bisa dibuat pada 12, 24, atau 30 bingkai per detik.
news-text-size-title = Ukuran teks dan jarak
news-text-size-body = Perbesar atau perkecil tulisan, buat halaman lebih lega atau lebih ringkas, dan pilih apa yang ditampilkan ubin dan bilah atas.
news-tag-tree-title = Tag di dalam tag
news-tag-tree-body = Taruh tag di bawah tag yang lebih luas, sehingga mencari kendaraan juga menemukan mobil dan sedan. Susun bertingkat di Pengaturan → Tag atau di halaman tag itu sendiri.
news-bulk-edit-title = Edit banyak sekaligus
news-bulk-edit-body = Pilih beberapa aset lalu tekan E untuk mengubah tag, lisensi, peringkat, dan lainnya sekaligus, dengan Urungkan.
news-backups-title = Cadangan terjadwal
news-backups-body = Cadangkan basis data setiap hari atau setiap minggu, simpan beberapa yang terbaru, dan salin masing-masing ke folder lain.
ui-undo = Urungkan
ui-today = hari ini
ui-yesterday = kemarin
ui-days-ago = { $days } hari yang lalu
ui-notifications = Notifikasi
ui-dismiss = Abaikan
ui-cancel = Batal
ui-lazy-loading = Memuat { $what }…
ui-lazy-failed = Tidak dapat memuat { $what }.
ui-lazy-reload = Muat ulang halaman

## ResetButton.vue

reset-title = Kembali ke bawaan: { $value }
reset-label = Kembali ke bawaan, { $value }

## SizeInput.vue

size-invalid = Ukuran seperti 100 GB, 512 MB, atau 1.5 TB
size-hint = Ukuran seperti 100 GB, 512 MB, atau 1.5 TB; angka saja berarti GB

## AuthPanel.vue (Pengaturan → Autentikasi)

auth-load-failed = Tidak dapat memuat pengaturan autentikasi: { $error }
auth-saved = Tersimpan. Berlaku untuk proses masuk berikutnya.
auth-method-internal = Internal
auth-method-internal-hint = Nama dan kata sandi yang disimpan Hoard, ditambahkan di Pengaturan → Akun.
auth-method-ldap-hint = Sebuah direktori memeriksa nama dan kata sandi yang diketik di halaman masuk: OpenLDAP, FreeIPA, LLDAP, atau server LDAP lain.
auth-method-ad-hint = Akun domain Windows masuk dengan nama dan kata sandi biasanya.
auth-method-oauth-hint = Tombol “Masuk dengan…” yang membuka Google, Microsoft, GitHub, Keycloak, Authentik, atau penyedia lain lalu kembali.
auth-session-unused = Setelah 30 hari tidak dipakai
auth-session-1h = 1 jam setelah masuk
auth-session-8h = 8 jam setelah masuk
auth-session-day = Sehari setelah masuk
auth-session-week = Seminggu setelah masuk
auth-session-30d = 30 hari setelah masuk
auth-session-hours = { $hours } jam setelah masuk
auth-role-view = Dapat melihat
auth-role-edit = Dapat mengubah
auth-role-admin = Admin
auth-role-word-view = dapat melihat
auth-role-word-edit = dapat mengubah
auth-role-word-admin = admin
auth-role-word-default = { $role } (peran bawaan)
auth-tls-starttls-hint = LDAP biasa (port 389) yang beralih ke TLS sebelum apa pun dikirim.
auth-tls-ldaps-hint = TLS sejak awal (port 636).
auth-tls-none = Tidak ada
auth-tls-none-hint = Kata sandi melintasi jaringan apa adanya. Hanya untuk jaringan yang Anda percayai.
auth-test-failed = Tidak dapat menguji: { $error }
auth-preset-custom = Lainnya (OpenID Connect)
auth-preset-custom-note = Keycloak, Authentik, Authelia, Okta, Zitadel, dan lainnya: berikan issuer-nya dan Temukan akan mengisi alamatnya.
auth-preset-google-note = Buat klien OAuth (Web application) di Google Cloud Console → APIs & Services → Credentials. Google tidak mengirim grup, jadi berikan peran di Pengaturan → Akun, dan matikan pembuatan akun saat pertama masuk kecuali siapa pun yang memiliki akun Google boleh masuk.
auth-preset-microsoft-note = Daftarkan aplikasi di Entra ID → App registrations (redirect Web ke alamat di bawah). Ganti “organizations” dengan ID tenant Anda agar hanya organisasi Anda yang dapat masuk. Untuk peran dari grup, tambahkan klaim groups di Token configuration: klaim itu mencantumkan ID grup.
auth-preset-github-note = Buat aplikasi OAuth di GitHub → Settings → Developer settings. GitHub tidak mengirim grup, jadi berikan peran di Pengaturan → Akun, dan matikan pembuatan akun saat pertama masuk kecuali siapa pun yang memiliki akun GitHub boleh masuk.
auth-preset-gitlab-note = Buat aplikasi di GitLab → Preferences → Applications (atau area admin instans Anda: ganti gitlab.com di alamatnya).
auth-discovered = Alamat penyedia sudah diisi.
auth-copied = Disalin
auth-copy-failed = Tidak dapat menyalin: pilih dan salin sendiri
auth-sign-in-with = Masuk dengan
auth-own-accounts-still-work = Akun Hoard sendiri tetap masuk dengan kata sandinya sendiri, jadi direktori atau penyedia yang mati atau salah diatur tidak dapat mengunci Anda di luar.
auth-sessions = Sesi
auth-sign-out-after = Keluarkan orang
auth-ldap-server = Server LDAP
auth-server-type = Jenis server
auth-server-type-custom = Kustom
auth-servers = Server
auth-server-n = Server { $n }
auth-remove-server-n = Hapus server { $n }
auth-remove = Hapus
auth-add-server = Tambahkan server
auth-servers-hint = Server berikutnya dicoba saat satu server tidak dapat dijangkau.
auth-security = Keamanan
auth-connection-security = Keamanan koneksi
auth-skip-verify = Jangan periksa sertifikat server (hanya untuk mencoba)
auth-ca = Otoritas sertifikat
auth-ca-placeholder = -----BEGIN CERTIFICATE-----  (kosong: yang dipercaya sistem)
auth-lookup = Mencari orang
auth-anonymously = Secara anonim
auth-reader-account = Akun pembaca
auth-reader-password = Kata sandinya
auth-saved-type-to-replace = Tersimpan: ketik untuk mengganti
auth-people-under = Orang ada di bawah
auth-name-attribute = Atribut nama
auth-only-matching = Hanya entri yang cocok dengan
auth-groups-under = Grup ada di bawah
auth-groups-under-placeholder = ou=groups,dc=example,dc=com  (kosong: hanya memberOf)
auth-their-groups = Grup mereka
auth-group-filter-hint = { "{" }dn{ "}" } adalah entri orang tersebut, { "{" }user{ "}" } nama yang dipakainya untuk masuk.
auth-test = Uji
auth-test-hint = Menjangkau setiap server dan masuk sebagai akun pembaca. Dengan nama dan kata sandi, juga masuk sebagai orang itu dan menunjukkan bagaimana Hoard memperlakukannya. Tidak ada yang disimpan.
auth-test-user = Orang yang dipakai untuk masuk
auth-test-user-placeholder = Orang yang dipakai untuk masuk (opsional)
auth-test-password = Kata sandinya
auth-testing = Menguji…
auth-test-connectivity = Uji konektivitas
auth-test-server-ok = terjangkau, dan akun pembaca berhasil masuk
auth-test-signed-in-before = { "" }
auth-test-signed-in-middle = { " " }berhasil masuk (
auth-test-signed-in-after = ).
auth-test-role = Perannya: { $role }.
auth-test-no-role = Orang ini tidak ada di grup mana pun yang tercantum di Peran, jadi akan ditolak.
auth-test-groups = Grup: { $groups }
auth-test-no-groups = Tidak ada grup yang ditemukan.
auth-provider = Penyedia
auth-redirect = Alamat redirect
auth-copy = Salin
auth-redirect-hint = Berikan ini kepada penyedia saat Anda membuat klien Hoard. Alamat ini berasal dari alamat publik di Pengaturan → Koneksi, atau alamat yang sedang Anda pakai.
auth-issuer = Issuer
auth-discover = Temukan
auth-client-id = ID klien
auth-client-secret = Rahasia klien
auth-authorization-url = Alamat otorisasi
auth-token-url = Alamat token
auth-userinfo-url = Alamat info pengguna
auth-userinfo-placeholder = (kosong: token ID menyatakan siapa orangnya)
auth-scopes = Scope
auth-name-from = Nama dari
auth-groups-from = Grup dari
auth-groups-from-placeholder = (tidak ada)
auth-button = Tombol
auth-button-placeholder = akun Anda
auth-accounts = Akun
auth-provision = Buat akun Hoard saat seseorang pertama kali masuk
auth-provision-on-hint = Jika tidak, admin menambahkan setiap orang lebih dulu, di Pengaturan → Akun.
auth-provision-off-hint = Admin menambahkan setiap orang lebih dulu, di Pengaturan → Akun, sambil memilih cara mereka masuk.
auth-open-to-anyone = Siapa pun yang memiliki akun { $provider } dapat masuk. Tambahkan grup peninjau di bawah, atau matikan ini dan tambahkan orang sendiri.
auth-new-accounts = Akun baru
auth-roles-from-groups = Peran dari grup
auth-roles-hint = Grup yang anggotanya mendapat tiap peran, satu per baris, menurut nama atau DN. Yang tertinggi yang cocok berlaku, dan diperiksa setiap kali masuk. Jika tidak ada yang dicantumkan, akun baru mendapat peran di atas dan admin mengubahnya setelahnya. Jika ada grup yang dicantumkan di Dapat melihat, hanya anggota grup yang tercantum yang boleh masuk.
auth-roles-hint-oauth = Grup yang anggotanya mendapat tiap peran, satu per baris, menurut nama atau DN (atau apa pun yang dicantumkan klaim groups). Yang tertinggi yang cocok berlaku, dan diperiksa setiap kali masuk. Jika tidak ada yang dicantumkan, akun baru mendapat peran di atas dan admin mengubahnya setelahnya. Jika ada grup yang dicantumkan di Dapat melihat, hanya anggota grup yang tercantum yang boleh masuk.
auth-saving = Menyimpan…
auth-save = Simpan

## HttpsPanel.vue (Pengaturan → Koneksi)

https-load-failed = Tidak dapat memuat HTTPS: { $error }
https-off-redirecting = HTTPS mati. Mengalihkan Anda ke http://
https-now-on = HTTPS aktif
https-saved = Tersimpan. Koneksi baru memakai sertifikat baru.
https-now-off = HTTPS mati
https-http3-failed-toast = HTTP/3 tidak dapat dimulai: { $error }
https-copied = Disalin
https-copy-failed = Tidak dapat menyalin: pilih dan salin sendiri
https-mode-off = Mati
https-mode-off-hint = Hoard melayani HTTP. Proksi atau terowongan dapat menyediakan HTTPS.
https-mode-own = Sertifikat Hoard sendiri
https-mode-own-hint = Hoard membuatnya untuk alamat-alamat server ini. Pasang otoritas sertifikat Hoard sekali di setiap perangkat, dan browsernya akan memercayainya.
https-mode-custom = Sertifikat saya
https-mode-custom-hint = Sertifikat yang sudah Anda miliki, mis. dari tailscale cert atau Let’s Encrypt. Browser memercayainya tanpa perlu memasang apa pun.
https-untrusted-own = Browser ini belum memercayainya untuk { $host }: pasang otoritas sertifikat Hoard di bawah. Anda akan melihat peringatan yang bisa dilewati.
https-untrusted-uncovered = Browser ini belum memercayainya untuk { $host }: sertifikat tidak mencakup alamat ini. Anda akan melihat peringatan yang bisa dilewati.
https-untrusted = Browser ini belum memercayainya untuk { $host }. Anda akan melihat peringatan yang bisa dilewati.
https-now = Saat ini
https-start-failed = HTTPS sudah diatur tetapi tidak dapat dimulai: { $error }
https-on-port = HTTPS aktif, di port { $port } seperti http://.
https-using-it = Browser ini terhubung melalui HTTPS.
https-open = Buka { $url }
https-trusted = Browser ini memercayainya.
https-cert-for-before = Sertifikat untuk{ " " }
https-cert-for-after = , sampai { $date }.
https-cert-for-after-own = , sampai { $date } (diperbarui sendiri).
https-not-covered-before = Sertifikat ini tidak mencakup{ " " }
https-not-covered-after = , alamat yang sedang Anda pakai.
https-is-off = HTTPS bawaan Hoard dinonaktifkan.
https-addresses = Alamat
https-addresses-hint = Sertifikat mencakup alamat yang ditemukan Hoard, dan alamat yang Anda tambahkan (nama yang diberikan router Anda, nama Tailscale).
https-remove-name = Hapus { $name }
https-another-address = Alamat lain
https-another-address-placeholder = Alamat lain, mis. nas.local
https-add = Tambah
https-your-cert = Sertifikat Anda
https-saved-cert-before = Tersimpan:{ " " }
https-saved-cert-after = { " " }dari { $issuer }, sampai { $date }. Tempel yang baru untuk menggantinya.
https-pem-before = Sertifikat (beserta rantainya) dan kunci privatnya, sebagai teks PEM: berkas yang diawali{ " " }
https-pem-after = .
https-certificate = Sertifikat
https-choose-file = Pilih berkas…
https-private-key = Kunci privat
https-checked-before = Untuk{ " " }
https-checked-after = , dari { $issuer }, sampai { $date }.
https-checked-after-days = , dari { $issuer }, sampai { $date } ({ $days } hari).
https-self-signed = Sertifikat ini self-signed: browser akan memperingatkannya.
https-key-matches = Kuncinya cocok.
https-where-to-get = Tempat mendapatkannya
https-get-tailscale-before = aktifkan HTTPS untuk tailnet Anda, lalu jalankan{ " " }
https-get-tailscale-after = { " " }di server dan unggah kedua berkasnya. Berlaku 90 hari: jalankan lagi dan unggah lagi sebelum itu.
https-get-acme-title = Let’s Encrypt atau klien ACME lain
https-get-acme-before = (certbot, acme.sh, lego) untuk domain milik Anda: unggah{ " " }
https-get-acme-and = { " " }dan{ " " }
https-get-acme-after = .
https-get-proxy-title = Reverse proxy
https-get-proxy = (Caddy, Traefik, nginx, Cloudflare Tunnel) yang memegang sertifikat: biarkan HTTPS mati di sini dan biarkan proxy mengirim http:// biasa ke Hoard.
https-trying = Mencobanya…
https-apply = Terapkan
https-apply-hint = Hoard mencoba pengaturan baru lebih dulu, dan mempertahankan yang lama jika tidak berhasil.
https-trust-title = Percayai Hoard di perangkat Anda
https-download-ca = Unduh hoard-ca.crt
https-trust-hint = Pasang otoritas sertifikat Hoard sekali di setiap perangkat, dan browsernya akan memercayai server ini (dan sertifikat apa pun yang dibuat Hoard untuknya nanti). Otoritas ini hanya dapat menjamin Hoard ini. Sidik jari (SHA-256):
https-ca-windows = Buka berkasnya → Install Certificate → Current User → Place all certificates in the following store → Browse → Trusted Root Certification Authorities → Finish. Mulai ulang browser.
https-ca-macos = Buka berkasnya; berkas itu masuk ke Keychain Access. Klik dua kali “{ $subject }” di sana → Trust → When using this certificate: Always Trust.
https-ca-ios-title = iPhone dan iPad
https-ca-ios = Unduh di Safari dan izinkan. Settings → Profile Downloaded → Install. Lalu Settings → General → About → Certificate Trust Settings → aktifkan “{ $subject }”.
https-ca-android = Settings → Security → More security settings → Encryption & credentials → Install a certificate → CA certificate, lalu pilih berkasnya. (Namanya sedikit berbeda antar ponsel; cari “certificate” atau “sertifikat” di Settings.)
https-ca-linux-1 = Debian dan Ubuntu:{ " " }
https-ca-linux-2 = . Fedora dan Arch:{ " " }
https-ca-linux-3 = . Chrome di Linux menyimpan daftarnya sendiri: Settings → Privacy and security → Security → Manage certificates → Import.
https-ca-firefox = Firefox menyimpan daftarnya sendiri: Settings → Privacy & Security → Certificates → View Certificates → Authorities → Import, lalu centang “Trust this CA to identify websites”.
https-ca-cli-title = Alat baris perintah hoard
https-ca-cli-before = { "" }
https-ca-cli-middle = , atau taruh path-nya di{ " " }
https-ca-cli-after = .
https-options = Opsi
https-redirect = Alihkan browser di perangkat lain dari http:// ke https://
https-redirect-hint = Hanya pemuatan halaman yang dialihkan. Alat baris perintah hoard, pekerja Unreal, skrip, dan aplikasi AI tetap berjalan di http://, begitu juga http://localhost di server itu sendiri.
https-http3-hint-before = Lebih cepat di Wi-Fi yang tidak stabil dan di ponsel. Memerlukan HTTPS, dan port UDP { $port } terbuka selain TCP (di Docker:{ " " }
https-http3-hint-after = ).
https-http3-running = Berjalan.
https-http3-waits = Dimulai saat HTTPS aktif.
https-http3-failed = HTTP/3 tidak dapat dimulai: { $error }
https-lockout-title = Jika Anda terkunci di luar
https-lockout-1 = { "" }
https-lockout-2 = { " " }di server itu sendiri selalu bisa lewat http:// biasa. Atau matikan HTTPS dari baris perintah server dan mulai Hoard lagi:{ " " }
https-lockout-3 = { " " }(di Docker:{ " " }
https-lockout-4 = , lalu{ " " }
https-lockout-5 = ).

## AccountPanel.vue (Pengaturan → Akun)

account-role-view = Dapat melihat
account-role-view-hint = Mencari, melihat pratinjau, dan mengunduh
account-role-edit = Dapat mengubah
account-role-edit-hint = Juga menambahkan, mengubah, memberi tag, mengoleksi, dan mengarsipkan
account-role-admin = Admin
account-role-admin-hint = Juga Pengaturan, akun, pemeliharaan, dan menghapus permanen
account-source-internal = Kata sandi Hoard
account-source-ldap = Kata sandi { $directory } mereka
account-source-oauth = Masuk dengan { $provider }
account-source-word-directory = direktori
account-load-failed = Tidak dapat memuat akun: { $error }
account-failed = { $what }: { $error }
account-password-failed = Tidak dapat mengubah kata sandi Anda
account-password-changed = Kata sandi diubah. Perangkat Anda yang lain sudah dikeluarkan.
account-add-failed = Tidak dapat menambahkan { $name }
account-added = { $name } kini dapat masuk.
account-role-failed = Tidak dapat mengubah apa yang dapat dilakukan { $name }
account-remove-title = Hapus { $name }?
account-remove-body = Orang ini dikeluarkan di mana pun dan tidak dapat masuk lagi. Apa pun yang ditambahkannya ke pustaka tidak dihapus.
account-remove = Hapus
account-remove-failed = Tidak dapat menghapus { $name }
account-token-failed = Tidak dapat membuat token
account-copied = Disalin
account-copy-token-failed = Tidak dapat menyalin: pilih token dan salin sendiri
account-copy-failed = Tidak dapat menyalin: pilih dan salin sendiri
account-revoke-title = Cabut “{ $name }”?
account-revoke-body = Apa pun yang masih memakainya akan ditolak mulai sekarang.
account-revoke = Cabut
account-revoke-failed = Tidak dapat mencabut “{ $name }”
account-disconnect-title = Putuskan { $app }?
account-disconnect-body = Aplikasi ini ditolak mulai sekarang, dan harus dihubungkan lagi untuk memakai Hoard.
account-disconnect = Putuskan
account-disconnect-failed = Tidak dapat memutuskan { $app }
account-guest-failed = Tidak dapat mengubahnya
account-never = belum pernah
account-you = Anda
account-sign-out = Keluar
account-signed-in-as-before = Masuk sebagai{ " " }
account-signed-in-as-admin = , seorang admin.
account-signed-in-as-edit = , yang dapat mengubah pustaka.
account-signed-in-as-view = , yang dapat melihat tetapi tidak dapat mengubah apa pun.
account-app-signin = Aplikasi Hoard memasukkanmu sendiri, jadi tidak ada kata sandi. Buat token akses di bawah untuk plugin mesin dan perintah hoard.
account-password-at-provider = Kata sandi Anda disimpan oleh penyedia yang Anda pakai untuk masuk, jadi ubah di sana.
account-password-at-directory = Kata sandi Anda disimpan oleh direktori yang Anda pakai untuk masuk, jadi ubah di sana.
account-current-password = Kata sandi saat ini
account-new-password = Kata sandi baru
account-new-password-again = Ulangi kata sandi baru
account-change-password = Ubah kata sandi
account-password-mismatch = Kata sandi baru tidak cocok.
account-password-rule = Minimal 8 karakter.
account-people = Orang
account-people-hint = Setiap orang dapat melihat (mencari, melihat pratinjau, dan mengunduh), juga mengubah pustaka (menambahkan, mengedit, memberi tag, mengoleksi, dan mengarsipkan), atau sekaligus menjadi admin (Pengaturan, akun, pemeliharaan, dan menghapus permanen).
account-you-tag = (Anda)
account-signs-in-oauth = Masuk dengan penyedia OAuth
account-signs-in-directory = Masuk dengan direktori
account-since = sejak { $date }
account-what-can-do = Apa yang dapat dilakukan { $name }
account-name = Nama
account-how-sign-in = Cara masuk
account-password-label = Kata sandi (minimal 8 karakter)
account-password-placeholder = Kata sandi (8+ karakter)
account-what-they-can-do = Apa yang dapat dilakukannya
account-add = Tambah
account-ai-apps = Claude dan aplikasi AI lain
account-ai-apps-hint = Tambahkan alamat ini ke Claude atau aplikasi MCP apa pun. Pertama kali, Anda mengizinkannya di sini, di browser; setelah itu aplikasi dapat mencari, mengambil, mendeskripsikan, dan memberi tag aset sebagai Anda.
account-claude-setup = Cara menambahkannya ke Claude
account-mcp-address = Alamat MCP Hoard
account-copy = Salin
account-claude-code-1 = jalankan{ " " }
account-claude-code-2 = , lalu{ " " }
account-claude-code-3 = { " " }untuk masuk.{ " " }
account-claude-code-4 = { " " }mendeskripsikan sebuah paket.
account-claude-ai = Settings → Connectors → Add custom connector, tempel alamatnya, lalu Connect. Semua ini terhubung dari server Anthropic, jadi Hoard harus dapat dijangkau dari internet lewat HTTPS.
account-claude-ai-local = Settings → Connectors → Add custom connector, tempel alamatnya, lalu Connect. Semua ini terhubung dari server Anthropic, jadi Hoard harus dapat dijangkau dari internet lewat HTTPS (alamat ini tidak: atur Alamat publik di Pengaturan → Koneksi).
account-connection-meta = untuk { $user } sejak { $since } · terakhir dipakai { $used }
account-no-apps = Belum ada aplikasi yang terhubung.
account-live = Sedang memakai Hoard
account-live-hint = Aplikasi yang meminta sesuatu ke Hoard dalam 10 menit terakhir. Daftar ini diperbarui sendiri.
account-live-last = terakhir: { $what } · { $when } · permintaan: { $calls }
account-tokens = Token akses
account-tokens-intro = Untuk yang tidak bisa masuk lewat browser: skrip, baris perintah, klien MCP, dan worker Unreal. Masing-masing dapat melakukan yang Anda pilih, sebatas yang Anda bisa, tetapi tidak pernah mengelola akun atau token.
account-lasting = Token jangka panjang
account-lasting-intro = Untuk baris perintah, skrip, dan worker Unreal. Ditampilkan sekali, lalu berfungsi sampai Anda mencabutnya.
account-bearer = Klien MCP dan program lain mengirimkannya di header:
account-tokens-admin = Anda melihat token dan aplikasi terhubung milik semua orang; orang lain hanya melihat miliknya sendiri.
account-made-before = { "" }
account-made-after = : salin sekarang. Token ini tidak ditampilkan lagi.
account-new-token = Token baru
account-cli-1 = Untuk CLI:{ " " }
account-cli-2 = , atau taruh di{ " " }
account-cli-3 = .
account-done = Selesai
account-token-meta = dibuat { $made } · terakhir dipakai { $used }
account-token-meta-by = dibuat { $made } oleh { $by } · terakhir dipakai { $used }
account-no-tokens = Belum ada token.
account-token-name = Apa yang akan memakainya
account-token-name-placeholder = Apa yang akan memakainya, mis. “Pekerja Unreal”
account-token-role = Apa yang dapat dilakukannya
account-make-token = Buat token
account-guests = Tamu
account-guests-allow = Izinkan siapa pun yang dapat menjangkau server menelusuri tanpa masuk
account-guests-hint = Tamu dapat mencari, melihat pratinjau, dan mengunduh, tetapi tidak dapat menambahkan, mengubah, atau menghapus apa pun, atau melihat Pengaturan.

## SignIn.vue

signin-create-title = Buat akun Anda
signin-title = Masuk
signin-setup-lede = Server ini belum memiliki akun. Akun yang Anda buat di sini dapat melakukan apa saja; tambahkan akun untuk orang lain dari Pengaturan → Akun nanti.
signin-overlay-lede = Siapa pun dapat menelusuri di sini, tetapi perubahan memerlukan akun.
signin-with = Masuk dengan { $provider }
signin-or-password = atau dengan nama dan kata sandi
signin-username = Nama pengguna
signin-name = Nama
signin-new-password = Kata sandi baru
signin-password = Kata sandi
signin-password-rule = Minimal 8 karakter.
signin-confirm-password = Konfirmasi kata sandi
signin-mismatch = Kedua kata sandi tidak cocok.
signin-setup-code = Kode penyiapan
signin-setup-code-hint-before = Kode yang diberikan kepada server ini di{ " " }
signin-setup-code-hint-after = .
signin-creating = Membuat…
signin-signing-in = Masuk…
signin-create = Buat akun
signin-submit = Masuk
signin-keep-browsing = Lanjut menelusuri
signin-directory-hint = Pakai nama dan kata sandi { $directory } Anda.
signin-forgot-1 = Lupa kata sandi Hoard? Di server, jalankan{ " " }
signin-forgot-2 = { " " }(di Docker,{ " " }
signin-forgot-3 = ) untuk membuat yang baru.

## SetupWizard.vue (kunjungan pertama ke server baru)

setup-title = Di mana pustaka Anda akan disimpan?
setup-lede = Pilih folder di server tempat Hoard menyimpan paket Anda, atau arahkan ke folder berisi paket yang sudah Anda miliki. Anda dapat menambahkan lokasi lain, di disk lain, dari Pengaturan nanti.
setup-lede-desktop = Pilih folder tempat Hoard menyimpan paket Anda, atau arahkan ke folder berisi paket yang sudah Anda miliki. Anda dapat menambahkan lokasi lain, di disk lain, dari Pengaturan nanti.
setup-unreachable = Tidak dapat menjangkau server: { $error }
setup-unreachable-desktop = Hoard tidak merespons: { $error }
setup-try-again = Coba lagi
setup-loading = Memuat…
setup-start = Mulai pustaka
setup-ready = Pustaka Anda siap
setup-managed-before = Paket baru masuk ke{ " " }
setup-managed-after = . Jatuhkan berkas, folder, atau arsip di mana saja di halaman ini untuk menambahkan yang pertama.
setup-watched-before = Hoard memantau{ " " }
setup-watched-after = ; paket muncul begitu ditemukan. Untuk juga mengunggah, tambahkan pustaka yang disimpan Hoard dari Pengaturan → Lokasi pustaka.
setup-open = Buka pustaka

## ConnectApp.vue (aplikasi seperti Claude meminta masuk)

connect-title = Hubungkan { $app }?
connect-lede-1 = { " " }akan dapat mencari, mengunduh, mendeskripsikan, dan memberi tag semua isi Hoard ini, atas nama{ " " }
connect-lede-2 = . Aplikasi ini tidak dapat mengelola akun atau token akses.
connect-back-before = Anda akan kembali ke{ " " }
connect-back-after = . Putuskan kapan saja di Pengaturan → Akun.
connect-allow = Izinkan
connect-cancel = Batal
connect-failed = Tidak dapat menghubungkan aplikasi ini
connect-go-library = Ke pustaka
connect-checking = Memeriksa…

## InsecureNotice.vue (baris yang tampil di atas http:// biasa)

insecure-text = Ini http:// biasa, jadi beberapa hal memerlukan HTTPS: 3D dengan WebGPU, clipboard modern, memasang Hoard sebagai aplikasi, dan konektor Claude.
insecure-switch = Beralih ke https://
insecure-set-up = Atur HTTPS
insecure-dismiss = Jangan tampilkan lagi

## FormatWizard.vue (Pengaturan → Berkas toko → mengajari Hoard berkas toko)

formatwizard-too-big = Berkas ini terlalu besar untuk dibaca sebagai berkas toko.
formatwizard-not-json = Berkas ini bukan JSON yang valid, jadi ditampilkan sebagai teks.
formatwizard-read-failed = Tidak dapat membaca berkas: { $error }
formatwizard-back-title = Kembali ke formulir?
formatwizard-back-body = Perubahan di TOML hilang: formulir menulis ulang format dari isinya sendiri.
formatwizard-back-to-form = Kembali ke formulir
formatwizard-miss-name = Berkasnya tidak memakai nama { $file }. Tambahkan ke Berkas.
formatwizard-miss-not-the-stores = Penanda berkas toko yang dipakainya tidak ada di berkas ini. Ubah Kenali dari.
formatwizard-miss-no-title = Tidak ada judul yang ditemukan di berkas ini. Pilih judulnya.
formatwizard-miss-short-name = bukan namanya
formatwizard-miss-short-not-the-stores = bukan milik toko
formatwizard-miss-short-no-title = tanpa judul
formatwizard-saved-packs = { $file } disimpan. { $packs } paket sedang dibaca lagi.
formatwizard-saved = { $file } disimpan.
formatwizard-save-failed = Tidak dapat menyimpan format: { $error }
formatwizard-zip-failed = Tidak dapat membuat zip: { $error }
formatwizard-stop-title = Berhenti mengajarkan berkas ini?
formatwizard-stop-body = Format tidak disimpan.
formatwizard-stop = Berhenti
formatwizard-label = Wizard format
formatwizard-changing = Mengubah { $name }
formatwizard-starting-from = Dimulai dari { $name }
formatwizard-title = Ajari Hoard berkas toko
formatwizard-place-1 = { "" }
formatwizard-place-2 = { " " }di{ " " }
formatwizard-place-3 = { "" }
formatwizard-edit-toml = Edit sebagai TOML
formatwizard-file-reference = Berkasnya, sebagai rujukan.
formatwizard-click-json = Klik { $field } di berkas.
formatwizard-click-text = Klik { $field } di berkas, atau pilih teksnya.
formatwizard-pick-first = Pilih kolom di kanan, lalu klik nilainya di sini.
formatwizard-loading = Memuat…
formatwizard-the-format = Formatnya
formatwizard-syntax-before = Sintaksnya ada di{ " " }
formatwizard-syntax-after = .
formatwizard-store = Toko
formatwizard-store-placeholder = Nama toko, seperti Kenney
formatwizard-files = Berkas
formatwizard-recognize = Kenali dari
formatwizard-recognize-json = Kunci yang hanya dimiliki berkas toko
formatwizard-recognize-text = Baris yang hanya dimiliki berkas toko
formatwizard-recognize-hint = Satu per baris; salah satunya sudah cukup. Diperlukan jika berkas lain memiliki nama yang sama.
formatwizard-seller = Penjual
formatwizard-seller-placeholder = Jika berkas tidak menyebutkannya
formatwizard-tags = Tag
formatwizard-tags-placeholder = Untuk semua yang dideskripsikannya, dipisahkan koma
formatwizard-fields = Kolom
formatwizard-selector = Selektor { $field }
formatwizard-clear = Hapus { $field }
formatwizard-pick = Pilih
formatwizard-what-it-reads = Yang dibacanya
formatwizard-read-title = Judul
formatwizard-read-seller = Penjual
formatwizard-read-license = Lisensi
formatwizard-read-url = Halaman toko
formatwizard-read-kind = Jenis
formatwizard-read-tags = Tag
formatwizard-read-origin = Dibuat di
formatwizard-read-size = Ukuran
formatwizard-also = { $format } juga membaca berkas ini. Format ini akan dicoba lebih dulu.
formatwizard-library = { $files } berkas di { $packs } paket memiliki nama yang diterimanya. Dari { $tried } yang dicoba, { $read } terbaca.
formatwizard-library-none = Tidak ada berkas di pustaka yang memiliki nama yang diterimanya.
formatwizard-share = Bagikan
formatwizard-share-hint = Zip berisi format, berkas ini sebagai sampelnya, dan hasil bacaan sampel itu, disusun seperti repositori Hoard, untuk dikirim agar semua orang mendapatkannya. Keluarkan dulu apa pun di sampel yang tidak boleh dibagikan.
formatwizard-sample = Sampel untuk dibagikan
formatwizard-download = Unduh { $file }
formatwizard-close = Tutup
formatwizard-use = Pakai di sini
formatwizard-cancel = Batal
settings-unreal-editor-what = { unreal-epic }
settings-unreal-download = Mengunduh editor Linux x86-64 yang sudah dikompilasi ke folder alat Hoard. Siapkan puluhan GB untuk arsip dan instalasi.
settings-unreal-github-step-link-go = Cara menautkannya
settings-unreal-github-step-token = Buat token GitHub (classic) dengan hanya read:packages yang dicentang.
settings-unreal-github-step-token-go = Buat token
settings-unreal-github-user = Nama pengguna GitHub
settings-unreal-github-token = Token
settings-unreal-github-token-kept = Tersimpan (ketik yang baru untuk menggantinya)
settings-unreal-github-save = Simpan info masuk
settings-unreal-github-forget = Putuskan
settings-unreal-github-saved = Info masuk GitHub tersimpan; mencoba mengunduh lagi
settings-unreal-github-forgotten = GitHub diputuskan
settings-unreal-github-from-server = Server ini juga diberi info masuknya sendiri (GHCR_TOKEN_FILE atau DOCKER_CONFIG); itu dipakai jika tidak ada yang tersimpan di sini.
settings-unreal-github-connect = Hubungkan GitHub…
settings-unreal-github-connect-title = Hubungkan GitHub
settings-unreal-github-connect-why = Epic membagikan Unreal Editor ke akun GitHub yang ditautkan ke Epic Games. Hoard hanya meminta izin membaca paket.
settings-unreal-github-sign-in = Masuk dengan GitHub
settings-unreal-github-enter-code = Setelah diklik, GitHub terbuka di tab baru. Masukkan kode ini di sana.
settings-unreal-github-waiting = Menunggu GitHub…
settings-unreal-github-expired = Kode itu sudah kedaluwarsa.
settings-unreal-github-denied = Proses masuk dibatalkan di GitHub.
settings-unreal-github-failed = Tidak bisa mendapatkan kode dari GitHub.
settings-unreal-github-again = Dapatkan kode baru
settings-unreal-github-before = Sebelum mulai
settings-unreal-github-before-what = Tautkan GitHub ke akun Epic Games Anda dan terima undangan EpicGames yang dikirim GitHub lewat email.
settings-unreal-github-use-token = Gunakan token saja
settings-unreal-github-use-sign-in = Masuk dengan GitHub saja
settings-unreal-github-no-password = Tidak ada kata sandi yang sampai ke Hoard
# Shown once GitHub is connected; $user is the GitHub user name.
settings-unreal-github-connected = Terhubung sebagai { $user }; mencoba mengunduh lagi
# $user is the GitHub user name Unreal Editor is downloaded as.
settings-unreal-github-as = Terhubung sebagai { $user }
settings-unreal-github-as-what = Unreal Editor diunduh sebagai akun GitHub ini.
settings-unreal-github-none = GitHub belum terhubung
settings-unreal-github-none-what = Diperlukan untuk mengunduh editor.
settings-unreal-github-change = Ubah…
settings-unreal-image = Versi atau image Unreal
settings-unreal-project = Proyek Unreal (opsional)
settings-unreal-project-what = Jika editor Anda dikompilasi untuk satu proyek, masukkan nama atau file .uproject proyek tersebut. Ekspor akan memakai pilihan plugin proyek itu. Proyeknya sendiri tidak dibuka atau diubah.
settings-editor-path = Masukkan jalur berkas executable { $tool } yang terpasang. Pemasangan otomatis hanya tersedia di Docker.
error-unreal-image = Masukkan versi Unreal 5, tag versi Epic dev/dev-slim, atau referensi image SHA-256 Epic.
error-github-no-app = Server ini tidak punya aplikasi GitHub untuk masuk; gunakan token saja.
error-github-unreachable = Tidak bisa menjangkau GitHub.
# $reason is GitHub's own explanation, in English.
error-github-refused = GitHub menolak proses masuk: { $reason }

## Fab account sync

fab-title = Fab
fab-what = { store-wizard-help }
fab-login = Masuk dengan Epic
fab-paste = { fab-code-invalid }
fab-sync = { store-wizard-open }
fab-pause = { upload-cancel }
fab-counts = Antrean: { $imported } · Tetap/dilewati: { $skipped } · Gagal: { $failed }
fab-code-invalid = Tempel authorizationCode atau JSON dari halaman masuk Epic.
fab-signin-failed = Gagal masuk ke Epic. Buka kembali halaman masuk untuk kode baru.
fab-sync-failed = { store-wizard-failed }
news-explorer-navigation-title = { explorer-title }
news-explorer-navigation-body = Seret dengan tombol kiri + kanan untuk menggeser · Dalam ukuran sebenarnya, model yang lebih besar dimuat dari jarak lebih jauh.

## Store account and catalog imports

stores-itch = Impor paket aset itch.io yang Anda miliki menggunakan kunci API. Game dan alat dilewati.
stores-catalog = { store-wizard-help }
stores-blenderkit = Impor model dan HDRI yang Anda tandai menggunakan kunci API BlenderKit. Aset berbayar memerlukan akses pada akun Anda; adegan dan material prosedural dilewati.
stores-start = { settings-ai-connect }
stores-invalid = Periksa kunci API dan opsi impor.
stores-connect-failed = Tidak dapat terhubung. Periksa kunci API dan koneksi jaringan Anda.
stores-sync-failed = { store-wizard-failed }
server-issues-server = Kesalahan server
server-issues-server-blurb = Kegagalan server yang tidak terduga dan peringatan operasional. Sertakan detail ini saat melaporkan bug.
store-wizard-open = Pilih item
store-wizard-new = Pilih yang baru
store-wizard-known = Pernah diimpor
store-wizard-fresh = Baru
store-wizard-review = Tinjau impor
store-wizard-import = Impor pilihan
store-wizard-back = Kembali
store-wizard-more = Tampilkan lagi
store-wizard-help = Pilih item untuk impor satu kali. Item baru dipilih secara bawaan. Hoard mengingat impor sebelumnya meskipun sudah dihapus atau Anda keluar. Tidak ada sinkronisasi otomatis.
store-wizard-force = Impor ulang item lama yang dipilih: ganti semua aset dan suntingannya, serta pulihkan berkas yang dihapus.
store-phase-catalog = Membaca pustaka…
store-phase-download = Mengunduh…
store-phase-inspect = Memeriksa aset portabel…
store-phase-extract = Mengekstrak…
store-wizard-failed = Impor tidak selesai. Periksa koneksi atau masuk lagi.
news-store-import-title = Lebih banyak toko di Hoard
news-store-import-body = Impor pembelian Fab dan itch.io, katalog Poly Haven dan ambientCG, serta markah BlenderKit melalui Pengaturan → Penambahan. { store-wizard-help }
store-wizard-progress = { $bytes } · { $seconds } · { upload-files-of }
store-import-items = Item: { $done } / { $total }
quicky-intro = Tautan sekali pakai untuk diberikan kepada asisten atau rekan tim. Siapa pun yang mengklaimnya mendapat token sendiri, yang hilang setelah tidak dipakai.
quicky-summary = { $role } · klaim dalam { $minutes } · dihapus setelah { $days } tanpa dipakai
quicky-options = Opsi
quicky-made = { $name }: kirim tautan ini kepada orang yang perlu akses. Tautan berfungsi sekali, sampai { $at }.
quicky-limits = Gunakan 1–1440 menit untuk klaim dan 1–365 hari tanpa aktivitas.
quicky-invalid = Tautan ini kedaluwarsa, dicabut, atau sudah diklaim.
quicky-minutes = Menit untuk klaim
quicky-days = Hari tanpa penggunaan
quicky-make = Buat tautan cepat
quicky-expires = Menunggu diklaim, sampai { $at }
quicky-idle-note = Dihapus setelah { $days } hari tanpa penggunaan.
quicky-claim-hint = Klaim sekali untuk menerima token akses. Salin sebelum meninggalkan halaman ini.
quicky-claim = Klaim token
unreal-epic = Hubungkan Epic di Menambahkan paket → Fab. Mode otomatis mengunduh editor Linux dan menjalankan ekspor tertunda.
quicky-title = Tautan cepat
quicky-link = Tautan cepat ini
quicky-api = API
news-quicky-access-title = { quicky-title }
news-quicky-access-body = { quicky-intro }
news-unreal-project-title = Unreal Editor
news-unreal-project-body = { unreal-epic } { unreal-browser-help } { settings-unreal-project-what }
https-browser-http = Browser ini terhubung melalui HTTP.
https-proxy = Proksi atau terowongan menyediakan HTTPS untuk browser ini.
https-server = HTTPS Hoard
unreal-browser-link = Tautan unduhan ZIP Epic
unreal-browser-help = Jika Epic meminta pemeriksaan browser, salin tautan unduhan ZIP Linux dari situsnya. Tautan tidak disimpan.
news-measured-views-title = { measured-heading }
news-measured-views-body = Halaman model menampilkannya dari enam sisi di atas kisi metrik, dengan ukurannya, bahan dan berat yang ditebak, serta tombol di bawah tiap tampilan untuk menjadikan sisi itu bagian depan. Agen mendapat gambar yang sama lewat MCP.
news-pack-cards-title = Paket sebagai kartu
news-pack-cards-body = Halaman paket menampilkan setiap paket sebagai kartu dengan sampul besar dan bilah isi paket, jenis demi jenis. Paket hanya menampilkan statusnya selama belum siap, dan filter muat dalam satu baris, di balik Filter di ponsel.
news-quiet-tags-title = Hanya tag yang mempersempit
news-quiet-tags-body = Bilah sisi menghilangkan tag yang sudah dimiliki semua hasil, seperti sfx saat melihat suara; tag yang Anda pilih tetap ada. Di atas kisi, klip yang ditumpuk pada ubin berkasnya dihitung terpisah dari berkas pendukung.
news-tidier-title = Layar yang lebih rapi
news-tidier-body = Bilah atas, bagian bawah detail aset, dan bilah aset terpilih masing-masing muat dalam satu baris, sisanya ada di ⋯. Pratinjau terbuka dengan gambar mini aset, bukan kotak kosong.
news-take-stacks-title = Klip satu berkas dalam satu ubin
news-take-stacks-body = Jika satu berkas berisi banyak klip animasi, penjelajahan menampilkannya sebagai satu ubin beserta jumlahnya. Cari klip dengan namanya, atau pilih Tampilkan semua di detailnya.
news-model-fronts-title = Lihat model dari depan
news-model-fronts-body = Tombol di atas pustaka menampilkan setiap model dari sisi yang ditetapkan sebagai depannya, jadi yang menghadap salah langsung terlihat.
news-hoardignore-title = Kecualikan file dari paket
news-hoardignore-body = Taruh file .hoardignore di folder paket, ditulis seperti .gitignore, dan Hoard tidak memasukkan file yang tercantum di dalamnya ke pustaka. File tetap di tempatnya.
observations-heading = Dipelajari saat dipakai
observations-what = Apa yang ditemukan agen dan orang saat memakai aset ini, disimpan untuk yang berikutnya. Seberapa yakin tiap temuan dilihat dari berapa banyak yang mengatakan hal sama.
observations-everywhere = di mana saja
observations-agree =
    { $count ->
        [one] { $count } mengatakan ini
       *[other] { $count } mengatakan ini
    }
observations-disagree =
    { $count ->
        [one] { $count } mengatakan lain
       *[other] { $count } mengatakan lain
    }
observations-others = juga dikatakan: { $values }
observations-all =
    { $count ->
        [one] { $count } observasi
       *[other] Semua { $count } observasi
    }
observations-retract = Tarik kembali
observations-retract-title = Tarik kembali: tetap tercantum, ditandai ditarik, dan tidak dihitung sebagai yang diketahui
observations-retracted = ditarik
observations-promote = Jadikan kolom
observations-promote-title = Isi kolom “{ $key }” milik aset dengan ini
observations-promoted = { $key } sekarang { $value }
observations-load-failed = Tidak dapat memuat yang dipelajari: { $error }
observations-failed = Tidak dapat mengubahnya: { $error }
observations-evidence = Bukti:
error-observation-key = Observasi memerlukan kunci, seperti “pivot” atau “clearance_m”.
error-observation-value = Observasi memerlukan nilai, paling banyak { $most } karakter sebagai JSON.
error-observation-not-found = Tidak ada observasi { $id } pada aset ini.
news-observations-title = Agen mengingat apa yang mereka pelajari
news-observations-body = Saat agen menemukan sesuatu ketika memakai aset (di mana pivot-nya, berapa ruang yang diperlukan, bahwa ia harus menempel di dinding), ia dapat mencatatnya lewat MCP, dan agen berikutnya melihatnya bersama aset itu. Halaman tiap aset mencantumkannya di “Dipelajari saat dipakai”.
placement-heading = Penempatan
placement-what = Di mana ia berdiri dan apa yang bisa diletakkan di atasnya, dihitung dari bentuknya untuk agen yang menata adegan. Mereka mengoreksinya, dan mencatat berapa banyak ruang yang dibutuhkannya, sebagai observasi.
placement-working = Sedang dihitung…
placement-failed = Tidak bisa menghitung cara ia berdiri: { $error }
placement-footprint = Tapak
placement-contact = titik yang menyentuh lantai: { $count }
placement-pivot = titik asalnya { $height } di atas titik terendahnya
placement-clearance = Ruang yang dibutuhkan
placement-side-front = depan
placement-side-back = belakang
placement-side-left = kiri
placement-side-right = kanan
placement-side-top = atas
placement-surfaces = Permukaan yang bisa menampung barang
placement-surface-size = { $width } × { $depth }
placement-surface-height = setinggi { $height }
placement-clear-above = { $height } lega di atas
placement-open-above = terbuka di atas
placement-not-usable = tidak bisa menampung apa pun
placement-corrected = dikoreksi
placement-none = Tidak ada tempat datar yang menghadap ke atas.
news-placement-title = Di mana model berdiri, dan apa yang berdiri di atasnya
news-placement-body = Hoard menghitung tapak sebuah model dan tempat datar yang bisa menampung barang lebih kecil (tingginya, ukuran yang bisa dipakai, dan ruang di atasnya) untuk agen yang menata adegan, lewat MCP dengan get_placement dan di halaman model pada bagian Penempatan. Agen mengoreksinya, dan mencatat berapa banyak ruang yang dibutuhkan model, sebagai observasi.
news-download-fold-title = Tombol unduh kini di akhir dan bisa dilipat
news-download-fold-body = Di detail aset, tombol unduh kini ada di akhir daftar, setelah semua yang lain, dan bisa dilipat hingga tinggal judulnya. Browser ini mengingat apakah kamu membiarkannya terlipat.
news-pieces-title = Setiap bagian kit menjadi model tersendiri
news-pieces-body = File model berisi bagian-bagian terpisah yang bernama, seperti kit properti, kini menampilkan setiap bagian sebagai model tersendiri: ditemukan, digambar, diukur, dan diunduh sendiri, serta dipotong ulang setiap kali file berubah.
