## Bedienerfoute

error-account-not-found = rekening nie gevind nie
error-asset-gone = bate nie gevind nie
error-asset-not-found = bate { $id } nie gevind nie
error-blob-not-found = blob { $hash } nie gevind nie
error-collection-not-found = versameling { $id } nie gevind nie
error-connection-not-found = verbinding nie gevind nie
error-derivative-not-found = { $kind }-afgeleide van { $id } nie gevind nie
error-measured-no-object = Hierdie model het geen stuk met die naam “{ $name }” nie. Dit het: { $names }
error-file-in-pack-not-found = { $path } in pak { $id } nie gevind nie
error-site-not-a-page = net webbladsye maak as bladsye oop
error-site-link-expired = hierdie bladsy se adres het verval; maak die bladsy weer vanuit Hoard oop
error-format-not-found = formaat { $file } nie gevind nie
error-frame-sheet-aseprite-only = net Aseprite-lêers het 'n raamblad
error-frame-sheet-frames = dit het een raam, of te veel om uit te lê
error-location-not-found = ligging { $id } nie gevind nie
error-maintenance-task-not-found = instandhoudingstaak { $id } nie gevind nie
error-open-upload-not-found = oop oplaai { $id } nie gevind nie
error-original-not-found = oorspronklike lêer van { $id } nie gevind nie
error-pack-not-found = pak { $id } nie gevind nie
error-preview-too-big = hierdie prent is te groot om 'n ligte voorskou van te maak
error-project-not-found = projek { $name } nie gevind nie
error-saved-search-not-found = gestoorde soektog { $id } nie gevind nie
error-sign-in-first = meld eers aan (of stuur 'n toegangstoken)
error-those-assets-not-found = daardie bates nie gevind nie
error-thumbnail-not-found = duimnael vir { $id } nie gevind nie
error-token-not-found = token nie gevind nie
error-upload-not-found = oplaai { $id } nie gevind nie
error-pack-needs-name = 'n pak het 'n naam nodig
error-no-library = daar is nog geen biblioteekligging om lêers in te stoor nie: voeg 'n bestuurde een by in Instellings → Biblioteekliggings
error-upload-failed = oplaai het misluk: { $reason }
error-upload-no-files = geen lêers in oplaai nie
error-analyze-nothing-to-do = niks om te doen nie: rules=false en LLM is af
error-too-many-assets = te veel bates in een versoek
error-change-not-found = daardie verandering is nie in hierdie bate se geskiedenis nie
error-bulk-by-look = 'n soektog volgens voorkoms kan nie alles op een slag gewysig word nie: kies eerder die bates
error-too-many-items = te veel items in een versoek
error-not-a-hash = nie 'n blake3-hekshash nie
error-merge-into-tag = into moet 'n etiket wees
# A tag asked about isn't one: $text is what was given.
error-not-a-tag = "{ $text }" is nie 'n etiket nie
error-not-a-character = net ’n karakter kan die een wees waarop sy skelet se animasies speel
# Putting a tag under a broader one would go round in a circle: $parent is already under $tag (or is it).
error-tag-parent-loop = { $parent } is reeds onder { $tag }, so { $tag } kan nie daaronder gaan nie
error-nothing-to-merge = niks om saam te voeg nie
error-selection-size = gee tussen 1 en { $max } bate-ID's
error-collection-needs-name = 'n versameling het 'n naam nodig
error-collection-exists = daar is reeds 'n versameling met die naam { $name }
error-collection-empty = versameling { $name } is leeg
error-song-not-found = liedjie { $id } nie gevind nie
error-song-not-a-part = { $id } is nie 'n klank wat deel van hierdie liedjie kan wees nie
error-song-two-packs = 'n liedjie se dele moet almal in een pak wees
error-song-too-few = 'n liedjie het ten minste twee klanke nodig
error-song-section = { $section } is nie 'n afdeling van 'n liedjie nie: gebruik een van { $sections }
error-unit-not-found = eenheid { $id } nie gevind nie
error-unit-gone = daardie eenheid bestaan nie meer nie
error-unit-needs-name = 'n eenheid het 'n naam nodig
error-unit-exists = daar is reeds 'n eenheid met die naam { $name }
error-unit-main-taken = { $name } het reeds 'n hoofbate ({ $asset }): gee daardie een eers 'n ander rol
error-conversion-failed = kon nie na { $format } omskakel nie: { $reason }
error-max-size = max moet 'n mag van twee van 64 tot 16384 wees
error-replace-ext = ext moet 'n kort lêeruitbreiding wees
error-empty-file = leë lêer
error-imitation-silent = Niks in die opname staan uit bo die agtergrond nie. Probeer weer nader aan die mikrofoon.
error-replace-duplicate = die omgeskakelde lêer is 'n duplikaat van een wat reeds in die pak is; die pakket is daarmee saamgevoeg
error-ai-address = Die KI-adres moet met http:// of https:// begin
error-hosted-key = Voer die API-sleutel vir { $provider } in
error-hosted-address = Die adres van die beeldsoekdiens moet met http:// of https:// begin
error-local-llm-action = action is list, download of delete, en die laaste twee het 'n model nodig
error-role = 'n Rol is view, edit of admin
error-admin-only = net 'n admin kan dit doen
error-view-only = hierdie rekening kan kyk maar niks verander nie: 'n admin kan dit verander in Instellings → Rekening
error-portal-only = meld by die portaal aan om rekeninge en tokens te bestuur
error-not-from-portal = hierdie versoek kom nie van die Hoard-portaal af nie
error-account-name = Kies 'n naam van hoogstens 64 karakters
error-password-length = Gebruik 'n wagwoord van minstens { $min } karakters
error-too-many-codes = Te veel verkeerde kodes: wag { $seconds } sekondes
error-already-set-up = Daar is reeds 'n rekening: meld aan
error-too-many-tries = Te veel verkeerde pogings: wag { $seconds } sekondes
error-directory-unavailable = Die gids kon nie jou wagwoord nagaan nie: { $reason }
error-password-elsewhere = Jou wagwoord word gehou deur die gids of verskaffer waarmee jy aanmeld
error-current-password = Jou huidige wagwoord is nie reg nie
error-account-source = 'n Rekening meld aan met Hoard (internal), 'n gids (ldap) of OAuth
error-account-exists = Daar is reeds 'n rekening met daardie naam
error-own-role = 'n Ander admin kan jou rol verander
error-remove-self = Jy kan nie jou eie rekening verwyder terwyl jy daarby aangemeld is nie
error-token-name = Noem die token na wat dit gaan gebruik, in hoogstens 80 karakters
error-token-role = 'n Token kan nie meer doen as die rekening wat dit maak nie
error-wrong-setup-code = Dit is nie die opstelkode wat in HOARD_SETUP_CODE aan die bediener gegee is nie
error-wrong-password = Daardie naam en wagwoord pas nie bymekaar nie
error-folder-missing = { $path } is nie daar nie ('n skyf wat nie gekoppel is nie?)
error-s3-path = 'n S3-ligging lyk soos s3://bucket
error-s3-address = die S3-adres moet met http:// of https:// begin
error-s3-header = 'n ekstra S3-kopreël lyk soos Name=value, en “{ $header }” is nie een nie
error-keychain = kon dit nie in die stelsel se sleutelring bewaar nie: { $reason }
error-not-built = hierdie kopie van Hoard is sonder { $feature } gebou
error-openai-auth-unreachable = kon nie auth.openai.com bereik nie
error-openai-unexpected = onverwagte antwoord van OpenAI
error-openai-answered = OpenAI het { $status } geantwoord: { $reason }
error-chatgpt-id-token-not-jwt = die ID-token is nie 'n JWT nie
error-chatgpt-id-token-issuer = die ID-token is van { $issuer }, nie { $expected } nie
error-chatgpt-id-token-audience = die ID-token is vir 'n ander toep
error-chatgpt-id-token-expired = die ID-token het verval
error-chatgpt-id-token-nonce = die ID-token behoort nie aan hierdie aanmelding nie
error-chatgpt-no-state = die adres het geen state nie; kopieer die hele adres
error-chatgpt-not-started = hierdie aanmelding is nie hier begin nie, of dit is meer as 15 minute gelede begin. Begin dit weer vanuit Instellings.
error-chatgpt-canceled = die aanmelding is gekanselleer
error-chatgpt-refused = ChatGPT het die aanmelding geweier: { $reason }
error-chatgpt-no-code = die adres het geen aanmeldkode nie; kopieer die hele adres
error-chatgpt-other-registration = ChatGPT het vir 'n ander registrasie van hierdie bediener geantwoord; begin die aanmelding weer
error-chatgpt-other-registration-desktop = ChatGPT het vir 'n ander kopie van Hoard geantwoord; begin die aanmelding weer
error-chatgpt-not-registered = ChatGPT het nie klaar Hoard geregistreer nie; begin die aanmelding weer
error-chatgpt-code-used = die aanmeldkode is reeds gebruik of het verval; meld weer aan
error-chatgpt-refused-code = ChatGPT het die aanmelding geweier ({ $code })
error-chatgpt-no-id-token = ChatGPT het geen ID-token gestuur nie
error-chatgpt-plan-not-allowed = Aangemeld, maar die gebruik van die plan is nie toegelaat nie. Meld weer aan en laat dit toe, of gebruik eerder 'n API-sleutel.
error-chatgpt-problem = ChatGPT: { $problem }
error-chatgpt-not-signed-in = nie by ChatGPT aangemeld nie; meld aan vanuit Instellings → KI-etikettering
error-chatgpt-refresh-later = ChatGPT kon nie nou die aanmelding verfris nie ({ $code }); dit sal later weer probeer word
error-chatgpt-signed-out-problem = ChatGPT het hierdie bediener afgemeld ({ $code }). Meld weer aan om aan te hou etiketteer met jou plan.
error-chatgpt-signed-out-problem-desktop = ChatGPT het Hoard afgemeld ({ $code }). Meld weer aan om aan te hou etiketteer met jou plan.
error-chatgpt-signed-out = ChatGPT het hierdie bediener afgemeld ({ $code }); meld weer aan vanuit Instellings → KI-etikettering
error-chatgpt-signed-out-desktop = ChatGPT het Hoard afgemeld ({ $code }); meld weer aan vanuit Instellings → KI-etikettering
error-openai-api-unreachable = kon nie api.openai.com bereik nie
error-openai-broke-off = die antwoord van OpenAI het afgebreek
error-chatgpt-kept-refusing = OpenAI het aangehou om die ChatGPT-aanmelding te weier; meld weer aan vanuit Instellings → KI-etikettering
error-chatgpt-request-failed = die versoek het misluk
error-chatgpt-cut-off = die antwoord is afgesny ({ $reason })
error-chatgpt-cut-off-no-reason = die antwoord is afgesny (geen rede gegee nie)
error-openai-ended-early = die antwoord van OpenAI het geëindig voordat dit volledig was
error-chatgpt-usage-limit = jou ChatGPT-plan se gebruik vir Hoard is vir eers op. Sien of verander die limiet by { $url }
error-chatgpt-not-eligible = hierdie ChatGPT-rekening of -werkruimte kan nie sy plan in ander toepe gebruik nie. Gebruik eerder 'n API-sleutel.
error-chatgpt-usage-unavailable = ChatGPT kon nie nou die plan se gebruik nagaan nie; dit sal later weer probeer word
error-chatgpt-unsupported = ChatGPT-plangebruik ondersteun nie { $param } met hierdie model nie
error-chatgpt-unsupported-images = ChatGPT-plangebruik ondersteun nie { $param } met hierdie model nie; kies 'n model wat prente aanvaar, of skakel die stuur van duimnaels af
error-chatgpt-unsupported-part = ChatGPT-plangebruik ondersteun nie 'n deel van die versoek met hierdie model nie
error-chatgpt-port = port is die een waarop die blaaier Hoard bereik
error-chatgpt-paste-address = plak die hele adres, wat met http://127.0.0.1 begin
error-too-many-hashes = hoogstens { $max } hashes op 'n slag
error-credits-pack = pak { $key }
error-credits-collection = versameling { $key }
error-format-too-long = die formaat is te lank
error-not-started = die bediener het nog nie begin nie
error-not-started-desktop = Hoard het nog nie begin nie
error-not-format-file = nie 'n formaat se lêer nie: { $name }
error-format-name = die naam het 'n letter of syfer van A tot Z of 0 tot 9 nodig
error-format-miss-name = die formaat se lêers aanvaar nie { $file } nie
error-format-miss-store = die formaat aanvaar nie { $file } vir dié van die winkel nie (sien require)
error-format-miss-title = die formaat vind geen titel in { $file } nie
error-cant-download-as = .{ $ext }-lêers kan nie as { $format } afgelaai word nie
error-only-images-resize = net prente kan van grootte verander word
error-https-no-certificate = Plak of laai eers jou sertifikaat en sy sleutel op
error-https-no-cert-found = Geen sertifikaat gevind nie: plak die teks wat met -----BEGIN CERTIFICATE----- begin
error-https-no-key-found = Geen privaat sleutel gevind nie: plak die teks wat met -----BEGIN PRIVATE KEY----- begin
error-https-several-keys = Daar is meer as een privaat sleutel: plak net die een wat by die sertifikaat hoort
error-https-key-password = Die sleutel is met 'n wagwoord beskerm: gee dit sonder een (openssl pkey -in key.pem -out plain.pem)
error-https-cert-not-pem = Die sertifikaat is nie geldige PEM nie
error-https-key-not-pem = Die privaat sleutel is nie geldige PEM nie
error-https-key-mismatch = Die sleutel behoort nie aan die sertifikaat nie. As jy 'n ketting gegee het, sit jou bediener se sertifikaat eerste
error-https-unusable = Die sertifikaat of sleutel kan nie gebruik word nie
error-https-expired = Hierdie sertifikaat het op { $date } verval
error-https-not-yet-valid = Hierdie sertifikaat is eers vanaf { $date } geldig
error-https-unreadable = Dit is nie 'n sertifikaat wat Hoard kan lees nie
error-https-bad-name = “{ $name }” is nie 'n adres wat 'n sertifikaat kan bevat nie
error-https-test-timed-out = die toetsverbinding het uitgetel
error-https-test-failed = die toetsverbinding het misluk
error-https-no-ca = Hoard het nog nie sy sertifikaatowerheid gemaak nie
error-https-unavailable = HTTPS is nie op hierdie bediener beskikbaar nie
error-https-certificate-mode = 'n Sertifikaat hoort by “My sertifikaat”
error-https-test = Die sertifikaat het nie in 'n toetsverbinding gewerk nie: { $reason }
error-nothing-to-retry = niks daar kan weer probeer word nie
error-ai-unreachable = kon nie { $url } bereik nie
error-ai-key-refused = { $url } het die API-sleutel geweier ({ $status })
error-ai-answered = { $url } het { $status } geantwoord: { $reason }
error-ai-not-json = { $url }/models het nie met JSON geantwoord nie
error-model-server-refused = die modelbediener: { $reason }
error-no-model-server = geen modelbediener antwoord by { $url } nie
error-not-llama-router = { $url } is nie 'n llama.cpp-bediener in router-modus nie, dus kan dit nie modelle aflaai nie
error-model-download = kon nie { $model } aflaai nie: { $reason }
error-model-delete = kon nie { $model } uitvee nie: { $reason }
error-unknown-kind = onbekende soort bate { $kind }
error-watched-is-folder = 'n gemonitorde ligging is 'n vouer op hierdie bediener
error-cant-reach = kan nie { $path } bereik nie: { $reason }
error-folder-full-path = gee die vouer se volle pad
error-cant-create = kan nie { $path } skep nie
error-cant-write = kan nie na { $path } skryf nie
error-cant-read = kan nie { $path } lees nie
error-overlaps-location = dit oorvleuel met die ligging { $name } ({ $path })
error-overlaps-data = dit oorvleuel met Hoard se datavouer ({ $path })
error-overlaps-cache = dit oorvleuel met Hoard se kasvouer ({ $path })
error-not-watched = { $name } is nie 'n gemonitorde vouer nie
error-watched-no-kinds = 'n gemonitorde vouer neem nie nuwe lêers aan nie, dus het dit geen soorte om te verander nie
error-keep-catch-all = maak eerder 'n ander ligging die vang-alles
error-location-holds-files = { $name } bevat nog lêers: skuif hulle eers na die ander liggings (POST /api/admin/locations/{ $id }/empty)
error-location-unreachable = { $name } kan nie bereik word nie, dus kan Hoard nie sê of dit nog lêers bevat nie
error-relocate-running = lêers word reeds tussen liggings geskuif; probeer weer wanneer dit klaar is
error-watched-not-moved = { $name } is 'n gemonitorde vouer: Hoard skuif nie sy lêers nie
error-no-other-location = daar is geen ander biblioteekligging om die lêers na te skuif nie: voeg eers een by
error-full-path = gee 'n volle pad
error-pick-folder = kies 'n vouer
error-task-running = “{ $task }” loop reeds
error-job-cant-stop = “{ $job }” kan nie gestop word sodra dit begin het nie
error-job-not-found = daardie taak wag of loop nie meer nie
error-task-cant-stop = “{ $task }” kan nie halfpad gestop word nie
error-task-not-running = “{ $task }” loop nie
error-token-account-gone = hierdie token se rekening bestaan nie meer nie, dus het dit geen gunstelinge of soektogte nie
error-favorites-too-many = hoogstens 10 000 op 'n slag
error-saved-search-name = 'n gestoorde soektog het 'n naam van hoogstens 80 karakters nodig
error-saved-search-too-long = daardie soektog is te lank om te stoor
error-hoard-seen = die skat kan hoogstens 32 soorte bates hou, elk benoem in kleinletters
error-news-seen = wat is nuut kan hoogstens 256 gesiene dinge hou, elk benoem in kleinletters, syfers en koppeltekens
error-texture-pattern-map = Die tekstuurnaampatroon het { "{" }map{ "}" } nodig, anders kry elke kaart van 'n materiaal dieselfde naam
error-texture-pattern-fields = Die tekstuurnaampatroon kan { "{" }name{ "}" }, { "{" }map{ "}" } en { "{" }size{ "}" } gebruik
error-texture-name-chars = Tekstuurname kan nie < > : " / \ | ? of * bevat nie
error-texture-map-type = Daar is geen kaarttipe met die naam { $role } nie
server-role-base-color = kleur
server-role-normal = normaal
server-role-normal-dx = normaal (DirectX)
server-role-roughness = grofheid
server-role-gloss = glans
server-role-metalness = metaalagtigheid
server-role-ao = omgewingsokklusie
server-role-orm = ORM
server-role-mra = MRA
server-role-rma = RMA
server-role-height = hoogte
server-role-bump = bult
server-role-cavity = holte
server-role-specular = spekulêr
server-role-opacity = ondeursigtigheid
server-role-emissive = emissie
server-role-translucency = deurskynendheid
error-texture-suffix-missing = Gee kaarte vir { $map } 'n agtervoegsel
error-texture-suffix-chars = Die agtervoegsel van kaarte vir { $map } kan nie < > : " / \ | ? of * bevat nie
error-texture-ending-missing = Elke eie einde het die einde nodig waarna gesoek moet word
error-texture-ending-chars = Eie eindes kan nie < > : " / \ | ? of * bevat nie
error-texture-ending-twice = { $ending } is twee keer in jou eindes
error-oauth-no-client-id = Hierdie skakel het geen client_id nie.
error-oauth-unknown-app = Hierdie toep is nie (meer) hier geregistreer nie. Begin weer vanuit die toep koppel.
error-oauth-redirect = Die toep het gevra om teruggestuur te word na 'n adres wat dit nie geregistreer het nie.
error-oauth-response-type = Hoard deel net aanmeldkodes uit (response_type=code).
error-oauth-pkce = Die toep moet PKCE met S256 gebruik om by Hoard aan te meld.
error-light-preview-images = net prente het 'n ligte voorskou
error-no-light-preview = geen ligte voorskou nie: { $reason }
error-no-frame-sheet = geen raamblad nie: { $reason }
error-thumbnail-source = onbekende duimnaelbron: { $source }
error-thumbnail-too-big = daardie prent is te groot vir 'n duimnael
error-thumbnail-models-only = net modelle neem 'n duimnael aan wat deur 'n blaaier geteken is
error-motion-2d-only = net 2D-animasies neem 'n bewegende duimnael aan wat deur 'n blaaier opgeneem is
error-not-a-picture = nie 'n prent wat Hoard kan lees nie: { $reason }
error-project-name = 'n projek het 'n naam van hoogstens 200 karakters nodig
error-project-too-big = hoogstens 'n miljoen bates in een projek
error-project-too-many-at-once = hoogstens 100 000 op 'n slag
error-server-name = Kies 'n naam van hoogstens { $max } karakters, op een reël
error-tool-setting = { $tool }: kies af, outomaties, of gee 'n pad
error-ai-model = Kies die model wat die KI-diens moet gebruik
error-public-address = Die publieke adres moet met http:// of https:// begin
error-update-hook-address = Die adres om vir bywerkings te roep moet met http:// of https:// begin
error-update-hook-auth = Die Authorization-kopreël kan nie reëlbreuke of ander beheerkarakters bevat nie
error-no-soundfont = Daar is geen SoundFont by { $path } op die bediener nie
error-no-soundfont-desktop = Daar is geen SoundFont by { $path } nie
error-soundfont-bad = { $name } is nie ’n SoundFont waarmee MIDI kan speel nie: { $reason }
error-workers = Agtergrondwerkers: tussen 1 en { $max }
error-unreal-workers = Unreal-omskakelings gelyktydig: tussen 1 en { $max }
error-workers-free-memory = Vrye geheue vir elke verdere taak: hoogstens { $max }%
error-db-log-limit = Databasislog: minstens { $min }, of 0 vir nooit
# Refusing to resume paused background work. $free and $need are sizes such as "1.2 GB".
error-resume-low-disk = Net { $free } is vry. Maak minstens { $need } plek, en hervat dan.
error-resume-cache-full = Hoard se kas is steeds by sy limiet: { $used } van { $limit }. Verhoog die limiet in Instellings → Werkverrigting, of maak plek, en hervat dan.
error-ai-batch = Bates per KI-versoek: tussen 1 en 200
error-conversion-cache = Omgeskakelde aflaaie: minstens 100 MB
error-cache-limit = Kaslimiet: minstens { $min }
error-motion-fps = bewegende duimnaels speel teen 12, 24 of 30 rame per sekonde
error-thumb-size = duimnaels is 128 of 256 pixels breed
error-backup-keep = Geskeduleerde rugsteun: hou 1 tot { $max }
error-backup-copy-to = Geskeduleerde rugsteun: { $path } is nie ’n gids op die bediener nie (gee sy volle pad)
error-conversion-keep-days = Omskakelreëls: hou oorspronklikes vir 1 tot { $max } dae
error-conversion-target = Omskakelreëls: Hoard kan nie lêers na { $format } omskakel nie
error-conversion-no-source = Omskakelreëls: elke reël het minstens een formaat nodig om om te skakel
# $ext is a file extension, like obj; $format is what it would become, like glb.
error-conversion-source = Omskakelreëls: .{ $ext }-lêers kan nie na { $format } omgeskakel word nie
error-conversion-twice = Omskakelreëls: .{ $ext } is in twee reëls
error-conversion-cant-undo = Hierdie lêer is nie deur 'n reël omgeskakel nie, of sy oorspronklike is uitgevee.
error-conversion-path-taken = Daar is nou 'n ander lêer by { $path }, dus kan die oorspronklike nie daarheen teruggaan nie.
error-limits-zero = Limiete kan nie nul wees nie
error-settings-object = 'n JSON-objek met instellings is verwag
error-bad-setting = foutiewe instelling: { $reason }
error-auth-default-role = Die verstekrol is view, edit of admin
error-auth-session-hours = Sessies duur tussen 1 uur en 'n jaar
error-auth-settings = foutiewe verifikasie-instellings: { $reason }
error-ldap-settings = foutiewe LDAP-instellings: { $reason }
error-ldap-no-server = Voeg die gidsbediener se adres by
error-ldap-base-dn = Sê waar mense se inskrywings is (die basis-DN)
error-ldap-username-attribute = Sê watter attribuut die naam bevat waarmee mense aanmeld
error-ldap-bind-dn = Gee die rekening wat mense opsoek, of soek hulle anoniem op
error-ldap-ca-cert = Die sertifikaatowerheid is nie 'n PEM-sertifikaat nie (-----BEGIN CERTIFICATE-----)
error-ldap-empty-server = 'n Gidsbediener se adres is leeg
error-ldap-server-form = { $server }: 'n gidsbediener se adres is host:port, ldap://… of ldaps://…
error-ldap-not-starttls = { $server }: dit is LDAPS, nie StartTLS nie
error-ldap-no-certificate = geen sertifikaat daarin nie
error-ldap-password-again = Gee weer die wagwoord van die rekening wat mense opsoek: die gestoorde een word net gestuur na die bedieners waarvoor dit gegee is
error-ldap-unreachable = geen gidsbediener kon bereik word nie ({ $reasons })
error-ldap-no-anonymous = die gids laat nie toe dat mense anoniem opgesoek word nie ({ $reason })
error-ldap-bind-failed = die rekening wat mense opsoek kon nie aanmeld nie ({ $reason })
error-ldap-search = soek { $name } onder { $base }
error-ldap-group-search = soek { $name } se groepe onder { $base }
error-ldap-several = { $count } inskrywings in die gids pas by { $name }: vernou die gebruikerfilter
error-ldap-password-check = die gids wou nie { $name } se wagwoord nagaan nie ({ $reason })
error-ldap-wrong-password = Die gids ken nie { $name } met daardie wagwoord nie
error-oauth-client-id = Gee die client ID wat die verskaffer vir Hoard gemaak het
error-oauth-addresses = Die magtigings- en token-adresse moet met https:// begin
error-oauth-userinfo-address = Die gebruikersinligting-adres moet met https:// begin
error-oauth-username-claim = Sê watter claim die persoon se naam bevat
error-oauth-secret-again = Gee weer die client secret: die gestoorde een word net gestuur na die token-adres waarvoor dit gegee is
error-oauth-issuer = Die issuer moet met https:// begin
error-oauth-discovery-unreachable = Kon nie { $url } bereik nie: { $reason }
error-oauth-discovery-status = { $url } het { $status } geantwoord
error-oauth-discovery-bad = { $url } is nie 'n discovery-dokument nie
error-oauth-discovery-incomplete = { $url } noem nie die magtigings- en token-adresse nie
error-signin-no-group = { $name } is nie in 'n groep wat Hoard mag gebruik nie
error-signin-other-source = Daar is reeds 'n Hoard-rekening met die naam { $name } wat op 'n ander manier aanmeld
error-signin-other-subject = Daar is reeds 'n Hoard-rekening met die naam { $name } vir iemand anders by die verskaffer
error-signin-no-account = { $name } het nog geen Hoard-rekening nie: 'n admin kan dit byvoeg in Instellings → Rekening
error-signin-bad-name = Daardie naam kan nie 'n Hoard-rekening wees nie (hoogstens 64 karakters)
error-oauth-off = Aanmelding met OAuth is nie aangeskakel nie
error-oauth-bad-authorization-address = die magtigingsadres is nie geldig nie
error-oauth-refused = Die verskaffer het jou nie aangemeld nie: { $reason }
error-oauth-no-code = Die verskaffer het jou sonder 'n aanmelding teruggestuur
error-oauth-expired = Daardie aanmelding het te lank geneem of is elders begin: probeer weer
error-oauth-no-claim = Die verskaffer het nie gesê wie jy is nie (geen { $claim }-claim nie)
error-oauth-no-sub = Die verskaffer het nie gesê wie jy is nie (geen sub- of id-claim nie)
error-oauth-token-unreachable = kon nie die verskaffer se token-adres bereik nie
error-oauth-token-refused = Die verskaffer wou nie die aanmelding voltooi nie: { $reason }
error-oauth-no-access-token = die verskaffer het geen toegangstoken gestuur nie
error-oauth-userinfo-unreachable = kon nie die verskaffer se gebruikersinligting-adres bereik nie
error-oauth-userinfo-refused = Die verskaffer wou nie sê wie aangemeld het nie ({ $status })
error-oauth-userinfo-not-json = die verskaffer se gebruikersinligting is nie JSON nie
error-format-no-name = name is leeg
error-format-no-files = files is leeg: sê watter lêers die formaat lees, soos ["*.json"]
error-format-empty-selector = leeg
error-format-unopened-bracket = 'n sluithakie sonder 'n openingshakie
error-format-unclosed-bracket = 'n hakie is nie gesluit nie
error-format-empty-step-dots = 'n leë stap (twee punte agter mekaar, of 'n punt aan enige kant)
error-format-unclosed-except = !( is nie gesluit nie
error-format-unclosed-filter = [ is nie gesluit nie
error-format-after-filters = { $rest } ná { $step } se sleutel en filters
error-format-except-needs-glob = !(…) kom ná 'n sleutel met * daarin
error-format-except-not-glob = !(…) kom ná 'n sleutel met * daarin, nie { $key } nie
error-format-empty-step = 'n leë stap
error-format-not-a-filter = [{ $filter }] is nie 'n filter nie: gebruik [], [key=value|other], [array], [string], [number], [bool] of [object]
error-format-filter-needs-value = [{ $filter }] het 'n sleutel en 'n waarde nodig
error-store-search-empty = niks om na te soek nie; tik die pak se naam
error-update-hook-not-set = stel eers 'n adres om te roep
error-upload-stalled = oplaai van { $path } het vasgeval; stuur daardie deel weer
error-upload-busy = { $path } word reeds geskryf
error-upload-incomplete = { $count } lêers is onvolledig, bv. { $files }
error-upload-no-files-listed = geen lêers nie
error-upload-not-part = { $path } is nie deel van oplaai { $id } nie, of die oplaai is gesluit
error-bad-path = foutiewe pad
error-upload-part-offset = { $offset } is nie waar 'n deel van { $path } begin nie
error-upload-interrupted = oplaai onderbreek: { $reason }
error-upload-part-long = deel { $part } van { $path } is langer as { $len } grepe
error-upload-part-short = deel { $part } van { $path }: { $got } grepe ontvang, { $len } verwag
error-upload-file-long = { $path } is groter as wat aangegee is
error-upload-file-short = { $path }: { $got } grepe ontvang, { $len } verwag
error-upload-complete = oplaai is reeds voltooi
error-already-imported = reeds ingevoer as “{ $name }”

## Bedienerteks

server-store-place-readme = README
server-store-place-folders = vouers
server-store-why-linked = Gekoppel in die pak se { $place }
server-store-why-same-title = Dieselfde titel as die pak se { $place }
server-store-why-by = Deur { $author }, genoem in die pak se { $place }
server-store-why-meshes = Omtrent soveel mase as die pak ({ $count })
server-store-why-textures = Omtrent soveel teksture as die pak ({ $count })
server-chatgpt-revoke-failed = Hier afgemeld, maar OpenAI kon nie ingelig word nie. Om seker te wees, ontkoppel Hoard in ChatGPT se Settings → Security and login → Sign in with ChatGPT.
server-chatgpt-signed-in-title = By ChatGPT aangemeld
server-chatgpt-signed-in = Hoard is aangemeld. KI-etikettering kan nou jou ChatGPT-plan gebruik.
server-chatgpt-signed-in-as = Hoard is aangemeld as { $email }. KI-etikettering kan nou jou ChatGPT-plan gebruik.
server-chatgpt-not-finished-title = Aanmelding nie voltooi nie
server-chatgpt-other-computer = As jy die aanmelding vanuit Hoard op 'n ander rekenaar begin het, kopieer hierdie bladsy se adres uit die adresbalk en plak dit daar in Hoard se Instellings.
server-back-to-settings = Terug na Instellings
server-issues-pack = Pakke wat nie bygevoeg kon word nie
server-issues-pack-blurb = Vee die pak uit en voeg dit weer by, of maak dit oop om te sien wat dit bevat.
server-issues-damaged = Gestoorde lêers wat beskadig of weg is
server-issues-damaged-blurb = Gevind deur “Gaan lêers na vir skade”. Herstel hulle uit 'n rugsteun of voeg hul pak weer by, en laat loop dan “Gaan lêers na vir skade” weer.
server-issues-folder = Gemonitorde vouers wat nie gelees kan word nie
server-issues-folder-blurb = Hul pakke word gelaat soos hulle is totdat die vouer weer gelees kan word.
server-issues-missing = Gemonitorde pakke waarvan die vouer weg is
server-issues-missing-blurb = Elke pak word 3 dae gehou ingeval sy vouer net vanlyn is, en dan verwyder.
server-issues-job = Agtergrondtake wat misluk het
server-issues-job-blurb = Weer probeer laat die taak weer van voor af loop.
server-issues-file = Lêers wat nie oopgemaak kon word nie
server-issues-file-blurb = Hoard kon hulle nie oopmaak of stoor nie. 'n Gemonitorde pak probeer hulle weer by sy volgende skandering; 'n lêer wat reeds in die biblioteek is, het behou wat dit voorheen gehad het.
server-issues-unpack = Argiewe wat nie uitgepak kon word nie
server-issues-unpack-blurb = Elkeen word as 'n gewone lêer in sy pak gehou, dus is niks daarbinne in die biblioteek nie.
server-issues-read = Lêers waaruit Hoard nie wys kon word nie
server-issues-read-blurb = Hulle is in die biblioteek, maar sonder die feite, etikette of duimnael wat die lees daarvan gee.
server-issues-render = Modelle waarop die duimnaelweergewer misluk het
server-issues-render-blurb = Hulle het geen duimnael nie. Om een in die kyker oop te maak, kan dalk nog werk, en kan een stoor.
server-issues-convert = Modelle wat Blender nie kon omskakel nie
server-issues-convert-blurb = Hulle het geen GLB-kopie nie, dus kan hulle nie in 3D gewys word nie.
server-issues-unreal = Unreal-pakkette wat nie omgeskakel kon word nie
server-issues-unreal-blurb = Die pak se Unreal-bladsy het die res van sy pakkette.
server-issues-reformat = Lêers wat 'n omskakelreël nie kon omskakel nie
server-issues-reformat-blurb = Hulle is gelaat soos hulle was.
server-issues-materials = Pakke waarvan die materiale nie uitgewerk kon word nie
server-issues-materials-blurb = Hul teksture is almal daar; hulle is net nie in materiale gegroepeer nie.
server-issues-material-thumb = Materiale sonder 'n duimnael
server-issues-material-thumb-blurb = Die materiaal is gevind, maar sy voorskou kon nie geteken word nie.
server-issues-store-files = Winkellêers wat nie gelees kon word nie
server-issues-store-files-blurb = Lêers van die winkel waar 'n pak vandaan kom, soos 'n Megascans-JSON, wat dit benoem en etiketteer.
server-issues-scan-again = Skandeer weer
server-issues-retry = Probeer weer
server-issues-reanalyze = Heranaliseer pak
server-issues-convert-again = Skakel weer om
server-issues-look-again = Kyk weer
server-issues-read-again = Lees weer
server-issues-blob-missing = Die gestoorde lêer is weg.
server-issues-blob-damaged = Die gestoorde lêer stem nie ooreen met wat gestoor is nie: dit is beskadig.
server-issues-folder-gone = Die vouer “{ $folder }” is nie gevind nie.
server-job-a-pack = 'n pak
server-job-ingest = Voer { $pack } in
server-job-retag = Her-etiketteer { $pack }
server-job-llm-tag = Etiketteer { $pack } met KI
server-job-convert = Skakel { $pack } om met Blender
server-job-unreal = Skakel Unreal-pakkette in { $pack } om
server-job-reformat = Skakel lêers in { $pack } volgens die omskakelreëls om
server-job-scan = Skandeer 'n gemonitorde vouer
server-job-relocate = Skuif lêers tussen biblioteekliggings
server-job-looks = Werk kleure en voorkoms uit
server-job-sounds = Luister na klanke
server-job-embed = Leer wat prente wys
server-job-hear = Leer hoe klanke klink
server-job-materials = Soek materiale in { $pack }
server-job-songs = Soek liedjies in { $pack }
server-job-read-files = Lees die lêers van { $pack }
server-job-measure = Meet die modelle in { $pack }
server-job-see-through = Teken die deursigtige prente in { $pack } weer
server-job-placement = Besig om uit te werk waar modelle staan
server-job-store-lookup = Soek 'n winkelbladsy op
server-maintenance-backup = Rugsteun die databasis
server-maintenance-backup-blurb = 'n Konsekwente kopie van die databasis (pakke, etikette, notas, versamelings en Instellings) in die rugsteunvouer langsaan. Die biblioteek se lêers is nie daarin nie: hulle verander nooit nadat hulle gestoor is nie, dus rugsteun enige lêersinkronisering hulle.
server-maintenance-scrub = Gaan lêers na vir skade
server-maintenance-scrub-blurb = Lees elke gestoorde lêer terug en vergelyk dit met sy vingerafdruk, om lêers te vang wat verrot het of van 'n skyf of NAS verdwyn het. Neem 'n ruk op 'n groot biblioteek.
server-maintenance-reanalyze = Heranaliseer elke pak
server-maintenance-reanalyze-blurb = Lees elke lêer weer met hierdie weergawe van Hoard: duimnaels, voorskoue, besonderhede en reëletikette word opnuut gemaak. Jou eie wysigings bly; die KI word nie weer gevra nie.
server-maintenance-clear-cache = Maak gekasde omskakelings skoon
server-maintenance-clear-cache-blurb = Gooi die lêers weg wat van “Laai af as”-omskakelings gehou is (hulle word weer gemaak wanneer hulle volgende keer gevra word) en wat onderbreekte werk agtergelaat het.
server-maintenance-gc = Vee ongebruikte lêers uit
server-maintenance-gc-blurb = Vee gestoorde lêers uit waarna niks meer verwys nie, soos die lêers van pakke wat vir altyd uitgevee is.
server-update-no-address = geen adres om te roep is gestel nie
server-update-no-answer = geen antwoord binne 30 sekondes nie

## Instellings: Voorkoms

appearance-language = Taal
appearance-language-auto = Blaaier s'n ({ $name })
appearance-scheme = Lig of donker
appearance-scheme-system = Stelsel
appearance-size-section = Teks en spasiëring
appearance-text-size = Teksgrootte
appearance-text-small = Klein
appearance-text-normal = Normaal
appearance-text-large = Groot
appearance-density = Spasiëring
appearance-density-comfortable = Gemaklik
appearance-density-compact = Kompak
appearance-tiles = Teëls
appearance-tiles-what = Wat elke teël in die biblioteek behalwe sy prent wys.
appearance-tile-names = Name
appearance-tile-details = Soort en grootte (pieksels, lengte, driehoeke)
appearance-tile-badges = Lêertipe op die prent
appearance-tile-motion = Speel animasies terwyl die wyser daaroor is
appearance-tile-motion-always = Hou animasies heeltyd aan die speel, nie net onder die wyser nie
appearance-top-bar = Boonste balk
appearance-top-bar-what = Laat weg wat jy nie gebruik nie. / gaan steeds na die soekkassie, en { $keys } maak steeds die opdragpalet oop.
appearance-top-activity = Agtergrondwerk
appearance-top-theme = Lig-en-donker-skakelaar
appearance-top-mic = Mikrofoon in die soekkassie, om klanke te vind deur een te maak
appearance-top-slash = Die /-wenk in die soekkassie
appearance-top-palette = Opdragpaletknoppie ({ $keys })
appearance-news = Wat is nuut
appearance-news-what = Nuwe dinge in Hoard kry ’n blink goue kolletjie totdat jy hulle gesien het, en die boonste balk versamel hulle op een plek. Wat jy gesien het, volg jou rekening.
appearance-news-point-out = Wys nuwe dinge uit

## Wortel

root-unreachable = Kon nie die Hoard-bediener bereik nie: { $error }
root-unreachable-desktop = Hoard antwoord nie: { $error }
root-desktop-reopen = Hierdie venster is afgemeld. Maak Hoard toe en maak dit weer oop om voort te gaan.
root-try-again = Probeer weer
root-lazy-connect = die toepverbinding
window-minimize = Minimeer
window-maximize = Maksimeer
window-restore = Herstel
window-close = Maak toe

## Toep: die biblioteek, sy boonste balk en filters

app-lazy-settings = instellings
app-lazy-archive = die argief
app-lazy-shortcuts = die kortpaaie
app-lazy-setup = opstelling
app-lazy-explorer = die maasverkenner
app-lazy-palette = die opdragpalet
app-lazy-bulk-edit = die grootmaatredigeerder
app-lazy-news = wat nuut is
app-lazy-pack-details = die pak se besonderhede
app-theme-system = Volg stelseltema
app-theme-light = Ligte tema
app-theme-dark = Donker tema
app-color-red = Rooi
app-color-orange = Oranje
app-color-yellow = Geel
app-color-green = Groen
app-color-teal = Blougroen
app-color-blue = Blou
app-color-purple = Pers
app-color-pink = Pienk
app-color-brown = Bruin
app-color-sand = Sand
app-color-gray = Grys
app-color-slate = Leiklip
app-color-black = Swart
app-color-white = Wit
app-color-swatch = { $color }: bates met baie { $lower } daarin
app-color-any = Enige kleur
app-color-pick = Kies enige kleur
app-color = Kleur
app-music = Musiek
app-tempo = BPM
app-tempo-min = van
app-tempo-max = tot
app-tempo-min-title = Musiek teen hierdie tempo of vinniger, in slae per minuut (die helfte of dubbel tel ook)
app-tempo-max-title = Musiek teen hierdie tempo of stadiger, in slae per minuut
app-key = Toonsoort
app-key-any = Enige toonsoort
app-key-major = Majeur
app-key-minor = Mineur
app-key-mix = En toonsoorte wat daarmee meng
app-key-mix-title = Sy verwante majeur of mineur en die toonsoorte ’n kwint aan weerskante, wat DJ’s daarmee meng
app-imitation-placeholder = whooom, pew, krssh
app-imitation-title = Skryf die geluid wat ’n klank maak soos jy dit sou spel: klanke wat so klink, kom eerste
app-imitation-record = Maak die geluid in die mikrofoon: klanke wat so klink, kom eerste
app-imitation-stop = Hou op opneem
app-imitation-heard = Jou geluid
app-imitation-mic-failed = Kon nie van die mikrofoon opneem nie: { $error }
app-retry = Probeer weer
app-undo = Ontdoen
app-search-failed = Soektog het misluk: { $error }
app-unreachable = Kon nie die bediener bereik nie: { $error }
app-unreachable-desktop = Hoard antwoord nie: { $error }
app-forget-project-title = Vergeet { $name }?
app-forget-project-body = Hoard hou op om dit te lys waar sy { $count } bates gebruik word, totdat sy volgende hoard sync dit weer vertel. Niks in die projek verander nie.
app-forget-project-confirm = Vergeet dit
app-forget-project-failed = Kon nie { $name } vergeet nie: { $error }
app-forget-project-label = Vergeet die projek { $name }
app-forget-project = Vergeet hierdie projek
app-save-name-like = soos { $name }
app-save-name-favorites = gunstelinge
app-search-saved = “{ $name }” gestoor: dit is in Filters, onder Joune
app-search-updated = “{ $name }” opgedateer
app-rank-alike = Mees eenders
app-rank-color = Meeste van die kleur
app-rank-match = Beste passing
app-rank-imitation = Klink die meeste so
app-sort = Sorteer
app-sort-name = Naam
app-sort-created = Geskep
app-sort-updated = Bygewerk
app-sort-size = Grootte
app-sort-rating = Gradering
app-sort-newest-first = Nuutste eerste
app-sort-oldest-first = Oudste eerste
app-sort-a-to-z = A tot Z
app-sort-z-to-a = Z tot A
app-sort-largest-first = Grootste eerste
app-sort-smallest-first = Kleinste eerste
app-sort-best-rated-first = Beste gegradeer eerste
app-sort-lowest-rated-first = Laagste gegradeer eerste
app-collection-added =
    { $count ->
        [one] { $count } bate
       *[other] { $count } bates
    } by { $name } gevoeg
app-collection-add-failed = Kon nie by die versameling voeg nie: { $error }
app-collection-removed = { $count } uit { $name } verwyder
app-collection-remove-failed = Kon nie uit die versameling verwyder nie: { $error }
app-unit-added =
    { $count ->
        [one] { $count } bate
       *[other] { $count } bates
    } by { $name } gevoeg
app-unit-removed = { $count } uit { $name } gehaal
app-unit-made =
    Eenheid { $name } geskep uit { $count ->
        [one] { $count } bate
       *[other] { $count } bates
    }
app-unit-show = Wys
app-ns-subject = Onderwerp
app-ns-style = Styl
app-ns-theme = Tema
app-ns-material = Materiaal
app-ns-map = PBR-kaart
app-ns-color = Kleur
app-ns-mood = Stemming
app-ns-genre = Genre
app-ns-license = Lisensie
app-ns-res = Resolusie
app-ns-duration = Lengte
app-ns-poly = Poligoontelling
app-ns-format = Formaat
app-ns-weight = Gewig
app-ns-tech = Tegnies
app-ns-blender = Blender-weergawe
app-ns-depth = Bisdiepte
app-ns-ucs = Klankkategorie (UCS)
app-ns-bpm = Tempo
app-ns-root = Grondnoot
app-ns-level = Luidheid
app-ns-ue = Unreal-klas
app-ns-engine = Enjin
app-ns-extracted = Herwonne bron
app-ns-script = Skrifstelsel
app-bulk-failed =
    Kon nie { $count ->
        [one] daardie bate
       *[other] daardie { $count } bates
    } verander nie: { $error }
# Copying the tags of the asset with the keyboard on it (C), to paste onto others (V).
app-tags-copied =
    { $count ->
        [one] { $count } etiket gekopieer
       *[other] { $count } etikette gekopieer
    }
app-tags-copy-none = { $name } het geen etikette om te kopieer nie
# Pasting (V) with nothing copied, or with copied text that isn't a list of tags.
app-tags-paste-none = Geen etikette gekopieer nie. Druk C op 'n bate om sy etikette te kopieer.
# Pasting tags that every one of the assets already has.
app-tags-paste-had =
    { $count ->
        [one] Dit het reeds daardie etikette
       *[other] Al { $count } het reeds daardie etikette
    }
# After pasting: $count tags were added to $assets assets.
app-tags-pasted =
    { $assets ->
        [one]
            { $count ->
                [one] { $count } etiket bygevoeg
               *[other] { $count } etikette bygevoeg
            }
       *[other]
            { $count ->
                [one] { $count } etiket by { $assets } bates gevoeg
               *[other] { $count } etikette by { $assets } bates gevoeg
            }
    }
app-bulk-untagged =
    { $tag } van { $count ->
        [one] { $count } bate
       *[other] { $count } bates
    } afgehaal
app-bulk-tagged =
    { $count ->
        [one] { $count } bate
       *[other] { $count } bates
    } met { $tag } geëtiketteer
app-bulk-review = Merk nagegaan
app-bulk-review-title = Merk die gekose bates as nagegaan: reëls en die KI laat hul etikette hierna met rus
app-bulk-unreview = Merk nie nagegaan nie
app-bulk-unreview-title = Haal die nagegaan-merk van die gekose bates af
app-bulk-reviewed =
    { $count ->
        [one] { $count } bate as nagegaan gemerk
       *[other] { $count } bates as nagegaan gemerk
    }
app-bulk-unreviewed =
    Nagegaan-merk afgehaal van { $count ->
        [one] { $count } bate
       *[other] { $count } bates
    }
app-bulk-accept = Hou geraaide etikette
app-bulk-accept-title = Hou elke etiket wat die reëls en die KI op die gekose bates gesit het as jou eie
app-bulk-accepted =
    Geraaide etikette behou op { $count ->
        [one] { $count } bate
       *[other] { $count } bates
    }
app-credits-failed = Kon nie die erkennings maak nie: { $error }
app-archived-assets =
    { $count ->
        [one] { $count } bate
       *[other] { $count } bates
    } geargiveer
app-archived-one = { $name } geargiveer
app-open-failed = Kon nie daardie bate oopmaak nie: { $error }
app-unnamed-pack = pak
app-unnamed-collection = versameling
app-unnamed-unit = eenheid
app-unnamed-asset = bate
app-home-version = Hoard { $version } — terug na die biblioteek
app-home = Terug na die biblioteek
app-search-label = Soek bates
app-search-placeholder = Soek name, paaie, etikette
# The search box's tooltip: what can be typed in it besides words. Keep the examples (rock, stone, moss, "dry moss") in
# the language, and keep the `or`, the minus and the quotes as they are: the search reads those.
app-search-syntax-title = Rots or klip: een van die twee · -mos: los uit · "droë mos": hierdie woorde saam · pack:bos: in 'n pakkie se naam
app-alt-leave-out = Alt-klik om dit uit te los
app-views = Aansigte
app-library = Biblioteek
app-packs = Pakke
app-packs-working = { $count } besig
app-update-title = Hoard { $version } is uit (hierdie bediener loop { $current }). Trek die nuwe image of binêre lêer en herbegin; die databasis gradeer homself op.
app-update = Bywerk
app-theme = Tema
app-sign-in = Meld aan
app-archive-title = Argief: { $contents }
app-archive = Argief
app-settings = Instellings
app-palette-title = Opdragpalet ({ $keys })
app-import-folder = Voer vouer in
app-add-files = Voeg lêers by
app-add-files-short = Voeg by
app-add-more = Meer maniere om by te voeg
app-more = Meer
app-split-label = Hoe om hierdie vouer in te voer
app-split-before = { "" }
app-split-after = { " " }bevat { $count } vouers of argiewe.
app-split-each = Voer elkeen as sy eie pak in ({ $count })
app-split-one = Voer in as een pak
app-cancel = Kanselleer
app-filters = Filters
app-done = Klaar
app-yours = Joune
app-favorites = Gunstelinge
app-needs-review = Moet nagegaan word
app-needs-review-title = Net bates wat nog niemand nagegaan het nie (werk saam met die ander filters)
# A filter in the Filters column: only assets with at least as many stars as the one picked beside it.
app-rated = Gegradeer
# Each of the five stars beside Rated, and what picking it keeps.
app-rated-min =
    { $count ->
        [one] { $count } ster of meer
       *[other] { $count } sterre of meer
    }
# The star picked now, which picked again shows assets of any rating.
app-rated-any = Klik weer om elke gradering te wys
app-forget-search-label = Vergeet die gestoorde soektog { $name }
app-forget-search = Vergeet hierdie soektog
# Beside each saved search in Filters: a house mark that makes it what the library opens to (only one is), and renaming it.
app-default-search-title = Maak die biblioteek met hierdie soektog oop
app-default-search-on-title = Die biblioteek maak met hierdie soektog oop. Klik om dit te stop.
app-default-search-label = Maak die biblioteek oop met { $name }
app-rename-search = Hernoem
app-rename-search-label = Nuwe naam vir { $name }
app-projects-title = Projekte wat van hier af hoard sync, met wat hul laaste sinkronisering gehad het
app-projects = Projekte
app-project-synced = { $when } gesinkroniseer
app-project-synced-by = { $when } deur { $who } gesinkroniseer
app-collections = Versamelings
app-units = Eenhede
app-units-title = Karakters en rekwisiete, elk met die bates waaruit dit bestaan
app-no-filters = Geen filters vir hierdie soektog nie.
app-kind = Soort
app-facets-more = Nog { $count }
app-facets-fewer = minder
app-searching = Soek tans…
app-searching-live = Soek tans
app-asset-count =
    { $count ->
        [one] { $count } bate
       *[other] { $count } bates
    }
app-clear-all = Maak alles skoon
app-save-name-label = Naam vir hierdie soektog
app-save-name-placeholder = Gee dit 'n naam
app-save = Stoor
app-save-search-title = Hou hierdie soektog in Filters, onder Joune
app-save-search = Stoor soektog
# Beside Save search, after a saved search was chosen and then changed: keep the changes in that saved search instead.
# Save search then reads "Save as new".
app-update-search = Werk “{ $name }” op
app-update-search-title = Hou wat nou gekies is in hierdie gestoorde soektog
app-save-search-new = Stoor as nuwe
app-select-title = Kies etlike bates om saam te etiketteer, te kategoriseer, te versamel, af te laai of te argiveer (X, of Ctrl-klik)
app-select = Kies
app-explore-title = Verken hierdie modelle in 3D
app-fronts-title = Wys modelle van voor, om dié wat verkeerd kyk raak te sien
app-tile-size = Teëlgrootte
app-supporting-title = glTF-buffers, materiaalbiblioteke, die kaarte van materiale, materiale wat net een model dra en die winkellêers wat modelle beskryf. Hulle kom saam wanneer jy aflaai wat hulle gebruik. ’n Spritevel se bladsye, en sy sprites wat die pak ook as aparte prente het, word saam met die vel gewys. ’n Bate wat die pak in verskeie formate het, word een keer gewys, in die formaat wat Hoard die beste lees.
app-supporting-hidden =
    { $count } ondersteunende { $count ->
        [one] lêer
       *[other] lêers
    } versteek
app-takes-stacked = Nog grepe op hul lêers gestapel: { $count }
app-takes-title = ’n Lêer met baie animasiegrepe wys as een teël wat sê hoeveel daar is. Wys lys elke greep apart; soek ’n greep se naam en jy vind dit in elk geval.
app-supporting-show = Wys
app-supporting-shown = Ondersteunende lêers ingesluit
app-supporting-hide = Versteek
app-folders = Vouers
app-folders-title = Sien die pak soos dit op die skyf was, een vouer op ’n slag
app-folders-label = Vouers van die pak
app-welcome-title = Laat val 'n batepak enige plek op hierdie bladsy
app-welcome-before = Zips, tarballs, vouers of los lêers werk almal. Hoard pak hulle uit, stoor elke lêer een keer volgens sy hash, lees groottes, lengtes en poligoontellings, en etiketteer alles sodat jy kan soek na dinge soos{ " " }
app-welcome-example-1 = grass footsteps
app-welcome-example-2 = pbr stone
app-welcome-or = { " " }of{ " " }
app-welcome-after = .
app-welcome-import-folder = Voer 'n vouer in
app-welcome-choose-files = Kies lêers
app-none-similar = Niks anders lyk nog baie soos { $name } nie.
app-none = Niks pas nie.
app-none-query = Niks pas by “{ $query }” nie.
app-none-imitation = Geen gemete klank klink nog veel soos “{ $word }” nie.
app-none-heard = Geen gemete klank klink nog veel soos jou geluid nie.
app-none-filters = Niks pas met hierdie filters nie.
app-none-query-filters = Niks pas by “{ $query }” met hierdie filters nie.
app-clear-search-filters = Maak soektog en filters skoon
app-loading-more = Laai meer
app-keys-hint = Pyltjiesleutels skuif, Enter maak oop, Spasie speel 'n klank, X of Ctrl-klik kies etlike (druk lank op raakskerms).
app-resize-label = Verander die grootte van die besonderhedepaneel
app-resize-title = Sleep om grootte te verander · dubbelklik vir die breedte wat pas
app-selected-label = Gekose bates
app-selected = { $count } gekies
# The button on the bar of picked assets that opens the editor for all of them at once.
app-edit-selected = Wysig…
app-edit-selected-title = Verander die etikette en velde van almal (E)
# Every match of the search is picked, including those not loaded yet.
app-selected-all =
    { $count ->
        [one] { $count } resultaat gekies
       *[other] Al { $count } resultate gekies
    }
app-pick-assets = Kies bates
app-download-zip = Laai zip af
app-credits-title = CREDITS.md vir die pakke waaruit hierdie kom: wie hulle gemaak het, hul lisensies en die erkenningsreëls waarvoor hulle vra
app-credits = Erkennings
app-prefer-sources-title = Unreal-SoundWaves en -teksture waarvan Hoard die oorspronklike lêer herwin het
app-prefer-sources = Herwonne WAV/PNG in plaas van .uasset ({ $count })
bag-clear = Maak die keuse skoon
bag-glb-heading = Modelle as GLB
bag-glb-text = Elke model as 'n .glb-lêer wat met Y op staan en vorentoe kyk, sy teksture as aparte lêers in 'n textures-gids wat die modelle deel. Alles anders gaan in soos dit is.
bag-glb-download = Laai GLB-zip af
bag-plain-heading = Lêers soos hulle is
bag-plain-text = Elke lêer soos dit ingevoer is, met wat dit nodig het, in 'n gids vir elke pak.
bag-remove = Haal { $name } uit die keuse
bag-more = en nog { $count }
app-bulk-tag-label = 'n Etiket om by die gekose bates te voeg, of daarvan af te haal
app-bulk-tag-placeholder = Etiket
app-bulk-tag-add-title = Voeg hierdie etiket by elke gekose bate
app-bulk-tag-add = Voeg by
app-bulk-tag-remove-title = Haal hierdie etiket van elke gekose bate af
app-bulk-tag-remove = Verwyder
app-remove-from-collection = Verwyder uit { $name }
app-make-song = Groepeer as 'n liedjie
app-make-song-title = Een liedjie uit hierdie klanke, elk 'n deel daarvan; kies ook 'n liedjie en die res gaan daarin
app-make-unit = Skep 'n eenheid uit die keuse
app-make-unit-title = 'n Eenheid vernoem na die eerste gekose model, wat sy hoofbate is; die res gaan in volgens soort
app-remove-from-unit = Haal uit { $name }
app-unfavorite = Haal uit gunstelinge
app-favorite = Gunsteling
app-select-all = Kies al { $count }
# Picks every match of the search, including those not loaded yet, to edit them all.
app-select-matching =
    { $count ->
        [one] Kies die { $count } resultaat
       *[other] Kies al { $count } resultate
    }
# The dialog that edits many picked assets at once (E). Its heading.
bulk-edit-title =
    { $count ->
        [one] Wysig { $count } baat
       *[other] Wysig { $count } bates
    }
# Its heading when editing every match of a search.
bulk-edit-title-all =
    { $count ->
        [one] Wysig { $count } resultaat
       *[other] Wysig al { $count } resultate
    }
bulk-edit-close = Maak toe
bulk-edit-tags = Etikette
bulk-edit-tag-add = Voeg 'n etiket by almal by
# Beside a tag: how many of the assets being edited have it, e.g. "3 of 12".
bulk-edit-tag-count = { $have } van { $count }
bulk-edit-untick = Ontmerk almal
bulk-edit-untick-title = Haal elke etiket af en merk dan dié om te behou
# Editing every match of a search: the tags listed are only the most used among them.
bulk-edit-tags-most-used = Die mees gebruikte etikette onder hulle
# In a field whose value differs between the assets: each keeps its own unless something is typed.
bulk-edit-mixed = Gemeng, los soos dit is
# In a field when editing every match of a search: each keeps its own unless something is typed.
bulk-edit-keep = Los soos dit is
# In a field that was emptied: saving clears it on all of them.
bulk-edit-cleared = Op almal skoongemaak
bulk-edit-reset = Sit terug soos dit was
bulk-edit-all-note = Dit verander elke resultaat, ook dié wat nog nie gelaai is nie, en kan nie in een stap ongedaan gemaak word nie.
bulk-edit-save =
    { $count ->
        [one] Stoor { $count } verandering
       *[other] Stoor { $count } veranderinge
    }
bulk-edit-nothing = Niks verander nie
bulk-edit-saved =
    { $count ->
        [one] { $count } baat opgedateer
       *[other] { $count } bates opgedateer
    }
app-archive-selected-title = Uit soektogte totdat hulle herstel of vir altyd uitgevee word, vanuit die Argief
app-drop-items = Laat val { $count } items om hulle by te voeg
app-drop = Laat val om by die hoard te voeg
app-drop-hint = Elke lêer of vouer op die boonste vlak word sy eie pak. Gigagrepe is geen probleem nie; groot lêers gaan voort as die verbinding wegval.

## Opdragpalet (CommandPalette.vue, met sy opdragte uit App.vue)

palette-group-go-to = Gaan na
palette-group-actions = Aksies
palette-group-theme = Tema
palette-group-news = Wat is nuut
palette-news-show = Wys wat nuut is
palette-news-mark-all = Merk alles wat nuut is as gesien
palette-news-keywords = nuut nuus veranderinge funksies vrystelling gesien new news
palette-group-kinds = Soorte
palette-group-packs = Pakke
palette-group-collections = Versamelings
palette-group-units = Eenhede
palette-group-projects = Projekte
palette-group-saved = Gestoorde soektogte
palette-group-assets = Bates
palette-hint-current = huidige
palette-library = Biblioteek
palette-library-keywords = bates rooster tuis assets grid home
palette-favorites = Gunstelinge
palette-favorites-keywords = ster sterre gehou starred stars liked
palette-packs = Pakke
palette-archive = Argief
palette-archive-keywords = asblik herwin uitgevee herstel trash recycle bin deleted restore
palette-stats = Biblioteekstatistieke
palette-stats-keywords = statistiek getalle grootte skyfspasie telling statistics numbers size disk space count
palette-copies = Byna-kopieë
palette-copies-keywords = duplikate dieselfde soortgelyk verklein omgeskakel vermorste spasie duplicates same similar resized converted wasted space dedupe
palette-search = Soek
palette-add-files = Voeg lêers by…
palette-add-files-keywords = oplaai invoer upload import
palette-import-folder = Voer 'n vouer in…
palette-import-folder-keywords = oplaai pak upload pack
palette-select-all = Kies al { $count } wat gewys word
palette-select-all-keywords = merk check
palette-select-several = Kies etlike…
palette-select-several-keywords = grootmaat veelvuldig etiket argiveer bulk multiple tag archive
palette-archive-selected = Argiveer die { $count } gekose
palette-archive-selected-keywords = uitvee verwyder asblik delete remove trash
palette-edit-selected = Wysig die { $count } gekose
# Words that find the action above when typed into the command palette.
palette-edit-selected-keywords = grootmaat verander etikette kategorie lisensie gradering
palette-paste-tags =
    { $count ->
        [one] Plak die gekopieerde etikette op die gekose bate
       *[other] Plak die gekopieerde etikette op die { $count } gekose
    }
palette-clear-selection = Maak die keuse skoon
palette-clear-filters = Maak filters skoon
palette-clear-filters-keywords = terugstel reset
palette-hide-supporting = Versteek ondersteunende lêers
palette-show-supporting = Wys ondersteunende lêers
palette-supporting-keywords = normaalkaarte grofheid maskers normal maps roughness masks
palette-account = Rekening en toegangstokens
palette-account-keywords = wagwoord aanmeld gebruiker token api password login user
palette-sign-out = Meld af ({ $name })
palette-sign-out-keywords = afmeld uitteken log out logout
palette-sign-in = Meld aan
palette-sign-in-keywords = aanmeld rekening wagwoord log in login account password
palette-settings = Instellings
palette-settings-keywords = blender ffmpeg llm ki etikettering unreal admin gereedskap voorkeure ai tagging tools preferences
palette-shortcuts = Sleutelbordkortpaaie
palette-shortcuts-keywords = hulp sleutels help keys
palette-theme-keywords = tema voorkoms modus theme appearance mode
palette-theme-variant-keywords = voorkoms kleur appearance color
palette-light-theme = Ligte tema: { $name }
palette-dark-theme = Donker tema: { $name }
palette-kind-all = Alle soorte (hou op om net { $kind } te wys)
palette-kind-only = Net { $kind }
palette-title = Opdragpalet
palette-placeholder = Soek bates, gaan na 'n pak, voer 'n opdrag uit…
palette-results = Resultate
palette-searching = Soek tans…
palette-no-match = Niks pas by “{ $query }” nie
palette-foot-move = skuif
palette-foot-run = voer uit
palette-foot-shortcuts = alle kortpaaie

## Sleutelbordkortpaaie (ShortcutsDialog.vue)

shortcuts-title = Sleutelbordkortpaaie
shortcuts-close = Sluit
shortcuts-anywhere = Oral
shortcuts-palette = Opdragpalet: soek, spring, voer uit
shortcuts-search = Soek
shortcuts-this-list = Hierdie lys
shortcuts-escape = Sluit, maak die keuse skoon, of sluit die besonderhede
shortcuts-library = Biblioteek
shortcuts-move = Skuif tussen teëls (of J en K)
shortcuts-open = Maak die besonderhede oop
shortcuts-play-sound = Speel of stop 'n klank
shortcuts-select = Kies of ontkies
shortcuts-favorite = Voeg by of haal uit jou gunstelinge
shortcuts-reviewed = Merk as nagegaan, of nie
shortcuts-tag = Voeg 'n etiket by
shortcuts-edit = Wysig wat gekies is
shortcuts-copy-tags = Kopieer sy etikette
shortcuts-paste-tags = Plak gekopieerde etikette op wat gekies is
shortcuts-key-click = klik
shortcuts-select-range = Kies 'n reeks
shortcuts-select-all = Kies alles wat gewys word
shortcuts-sound-player = Klankspeler
shortcuts-play-pause = Speel of pouseer
shortcuts-skip = Spring terug of vorentoe
shortcuts-start-end = Begin of einde
shortcuts-image-inspector = Prentinspekteur
shortcuts-zoom = Zoem in of uit
shortcuts-fit = Pas in die venster
shortcuts-actual-pixels = Werklike pixels
shortcuts-tile = Teël 3×3 om die nate na te gaan
shortcuts-background = Volgende agtergrond
shortcuts-channel = Wys een kanaal

## KindChips.vue

kinds-group = Batesoorte

## TagChip.vue

tag-title-with-source = { $tag } ({ $source })
tag-source-human = deur 'n persoon bygevoeg
tag-source-rule = van die vanlyn etiketteerder
tag-source-meta = uit die lêer gemeet
tag-source-ai = deur KI voorgestel
tag-remove = Verwyder etiket { $tag }
tag-accept = Hou etiket { $tag }
tag-accept-title = Hou hierdie raaiskoot as jou eie etiket
tag-reject-title = Verwyder dit; die etiketteerder sit dit nie terug nie
# In the list offered while typing a tag: before a tag nobody has used yet, which adding will create.
tag-suggest-new = Nuwe etiket
# Heading over tags in use that look like the new one typed (a plural, another spelling, a typo).
tag-suggest-near = Bedoel jy
# After a tag offered because what was typed is an old name that was merged into it.
tag-suggest-alias = was { $alias }

## ActivityIndicator.vue

activity-label-idle = Agtergrondaktiwiteit: ledig
activity-label-running = Agtergrondaktiwiteit: { $running } besig
activity-label-queued = Agtergrondaktiwiteit: { $running } besig, { $queued } in die tou
activity-title = Agtergrondaktiwiteit
activity-unreachable = Kan nie die bediener bereik nie
activity-unreachable-desktop = Hoard antwoord nie
activity-empty = Niks loop nie. Invoere, etikettering, omskakelings en zip-aflaaie verskyn hier terwyl hulle werk.
activity-queued = in die tou
activity-stop = Stop “{ $what }”
activity-stop-tagging = Stop alle KI-etikettering ({ $count })
activity-seconds = { $s } s
activity-minutes = { $min } min
activity-hours = { $h } h { $min } min
activity-percent = { $pct }%

## AssetTile.vue

tile-triangles = { $count } driehoeke
tile-takes = { $count } grepe
tile-label = { $name }, { $category }
tile-label-detail = { $name }, { $category }, { $detail }
tile-parts = { $count } dele
tile-play = Speel { $name }
tile-pause = Pouseer { $name }
tile-favorite = Maak { $name } 'n gunsteling
tile-in-favorites = In jou gunstelinge
tile-add-favorite = Voeg by jou gunstelinge (F)
tile-more-like = Meer soos { $name }
tile-more-like-this = Meer soos hierdie
tile-select = Kies { $name }

## CollectionPicker.vue

collections-add = Voeg by versameling
collections-menu = Versamelings
collections-find-label = Vind of skep 'n versameling
collections-find-placeholder = Vind of benoem 'n nuwe versameling
collections-create = Skep
collections-empty = Nog geen versamelings nie. Tik 'n naam om een te begin.
units-add = Voeg by eenheid
units-menu = Eenhede
units-role-label = As
units-skin-label = Watter skin of variant
units-skin-placeholder = Etiket (rooi, winter…)
units-find-label = Vind of benoem 'n eenheid
units-find-placeholder = Vind of benoem 'n nuwe eenheid
units-create = Skep
units-empty = Nog geen eenhede nie. Tik 'n naam om een te begin.
unit-role-main = Hoof
unit-role-look = Voorkoms
unit-role-rig = Rig
unit-role-animation = Animasie
unit-role-part = Deel
unit-role-skin = Skin
unit-role-variant = Variant
unit-role-sound = Klank
unit-role-extra = Ekstra
unit-load-failed = Kon nie die eenheid laai nie: { $error }
unit-change-failed = Kon nie die eenheid verander nie: { $error }
unit-member-removed = { $asset } uit { $name } gehaal
unit-member-remove = Haal { $asset } uit { $name }
unit-member-archived = In die argief: uit soektogte totdat dit herstel word
unit-rename-label = Eenheid se naam
unit-rename = Hernoem
unit-delete = Vee eenheid uit
unit-delete-title = Vee die eenheid { $name } uit?
unit-delete-body =
    { $count ->
        [one] Sy bate bly in die biblioteek.
       *[other] Sy { $count } bates bly in die biblioteek.
    }
unit-deleted = Eenheid { $name } uitgevee
unit-count =
    { $count ->
        [one] { $count } bate
       *[other] { $count } bates
    }
unit-empty = Nog niks in hierdie eenheid nie. Voeg bates daarby vanuit hul besonderhede, elk met sy rol.

## FolderPicker.vue

folders-list = Vouers
folders-close = Sluit
folders-browse = Blaai…
folders-up-title = Een vouer op
folders-up = Op
folders-this-computer = Hierdie rekenaar
folders-none = Geen vouers hierin nie.

## LocationForm.vue

locations-mode-question = Wat moet Hoard met hierdie vouer doen?
locations-mode-managed = Eis dit op: Hoard hou my pakke hier
locations-mode-managed-hint = Pakke wat jy oplaai of invoer, word hierheen gekopieer, en Hoard hou hulle in orde. Die vouer behoort nou aan Hoard, so los die inhoud daarvan uit.
locations-mode-watched = Hou dit dop: my pakke is reeds hier
locations-mode-watched-hint = Elke vouer daarbinne word 'n pak. Hoard lees die lêers waar hulle is en verander, skuif of vee hulle nooit uit nie, en tel nuwe vouers op soos hulle verskyn.
locations-folder-desktop = Vouer
locations-folder-placeholder = Die vouer waarin jou pakke is
locations-folder-hint-managed = Hoard skep dit as dit nie daar is nie. In Docker is dit 'n vouer wat jy in die houer gekoppel het.
locations-folder-hint-managed-desktop = Hoard skep dit as dit nie daar is nie.
locations-folder-hint-watched = In Docker, koppel eers die vouer in die houer (net-lees is goed), en kies dit dan hier.
locations-folder-hint-watched-desktop = Hoard lees dit net: niks daarin word verander nie.
locations-name = Naam
locations-name-placeholder-managed = Biblioteek
locations-name-placeholder-watched = My pakke
locations-files = Lêers wat hierheen gaan
locations-catch-all = Ook alles wat geen ander ligging neem nie
locations-kinds-hint = 'n Nuwe pak se lêers gaan na die ligging wat hul soort aanmerk. Die res gaan na die vang-alles.
locations-files-all = Almal, vir eers. Voeg later meer liggings by vanuit Instellings om sommige soorte (musiek, byvoorbeeld) na 'n ander skyf te stuur.
locations-first-watched-note = Oplaai het 'n biblioteek nodig wat Hoard hou. Jy kan later een byvoeg vanuit Instellings → Biblioteekliggings.
locations-checking = Gaan die vouer na…
locations-add = Voeg ligging by
locations-cancel = Kanselleer

## LocationsPanel.vue

locations-failed = { $what }: { $error }
locations-load-failed = Kon nie die biblioteekliggings laai nie
locations-takes-and-rest = { $kinds }, en alles anders
locations-takes-rest = Alles wat die ander nie neem nie
locations-takes-everything = Alles
locations-takes-nothing = Nog niks nie
locations-save-failed = Kon nie die ligging stoor nie
locations-unwatch-title = Hou op om { $name } te monitor?
locations-unwatch-body =
    Sy { $count ->
        [one] { $count } pak
       *[other] { $count } pakke
    } verlaat die hoard, saam met hul etikette en notas. Die lêers in die vouer word nie aangeraak nie.
locations-unwatch-body-empty = Die lêers in die vouer word nie aangeraak nie.
locations-unwatch = Hou op monitor
locations-remove-title = Verwyder { $name }?
locations-remove-body = Enige lêers daarin skuif eers na die ander liggings, volgens soort; dit verdwyn sodra dit leeg is. Niks gaan verlore nie.
locations-remove-body-only = As dit lêers bevat, voeg eers 'n ander ligging by waarheen hulle kan skuif.
locations-remove = Verwyder
locations-removed = { $name } verwyder
locations-emptying = Skuif die lêers uit { $name }; dit word verwyder wanneer dit klaar is
locations-offline-title = { $name } kan nie bereik word nie
locations-offline-body = Sy lêers kan nie uitgeskuif word terwyl dit vanlyn is nie. Verwyder dit in elk geval? Enige lêers wat nog daarop is, sal as vermis verskyn.
locations-remove-anyway = Verwyder in elk geval
locations-remove-failed = Kon nie { $name } verwyder nie
locations-rebalancing = Skuif gestoorde lêers na die liggings wat hul soort neem
locations-rebalance-failed = Kon nie die lêers skuif nie
locations-scanned-never = nog nie geskandeer nie
locations-scanned-now = so pas geskandeer
locations-scanned-minutes = { $mins } min gelede geskandeer
locations-scanned-hours = { $hours } h gelede geskandeer
locations-scanned-date = { $date } geskandeer
locations-scan-failed = Kon nie { $name } skandeer nie
locations-watching = Monitor { $name }
locations-added = { $name } bygevoeg
locations-loading = Laai…
locations-managed-title = Biblioteke wat Hoard hou
locations-watched-title = Gemonitorde vouers
locations-managed-hint = Oplaaie en invoere word hierheen gekopieer. Elke ligging neem die soorte wat dit aanmerk; die vang-alles neem die res.
locations-watched-hint = Vouers met pakke wat geïndekseer word waar hulle is. Hoard verander nooit die lêers daarin nie, en soek elke 15 minute na nuwe en verwyderde vouers.
locations-managed-empty = Nog geen nie, dus is daar nêrens om 'n oplaai te sit nie. Voeg hieronder een by.
locations-reachable = Bereikbaar
locations-unreachable-now = Kan nou nie bereik word nie
locations-catch-all-tag = vang-alles
locations-packs =
    { $count ->
        [one] { $count } pak
       *[other] { $count } pakke
    }
locations-unreachable = kan nie bereik word nie
locations-scanning = Skandeer…
locations-scan = Skandeer nou
locations-edit = Wysig
locations-catch-all-locked = Om dit te verander, maak 'n ander ligging die vang-alles
locations-edit-hint-before = Geld vir lêers wat van nou af bygevoeg word. Om te skuif wat reeds gestoor is, gebruik
locations-edit-hint-after = hieronder.
locations-save = Stoor
locations-rebalance = Skuif gestoorde lêers om te pas
locations-rebalance-hint = Nadat jy verander het wat 'n ligging neem: lêers wat reeds gestoor is, skuif na die ligging waarheen hul soort nou gaan.
locations-add-title = Voeg 'n ligging by
locations-add-hint = Nog 'n skyf vir sommige soorte lêers, of 'n vouer met pakke wat jy reeds het.
locations-kind-question = Watter soort ligging is dit?
locations-kind-folder = ’n Vouer
locations-kind-folder-hint = ’n Vouer op ’n skyf of NAS-deel wat in die houer gekoppel is, of een wat Dropbox, Google Drive, OneDrive of iCloud Drive gesinchroniseer hou. Hoard kan lêers daar hou, of pakke dophou wat jy reeds het.
locations-kind-folder-hint-desktop = Op hierdie rekenaar, ’n ander skyf of ’n NAS-deel, of een wat Dropbox, Google Drive, OneDrive of iCloud Drive gesinchroniseer hou. Hoard kan lêers daar hou, of pakke dophou wat jy reeds het.
locations-kind-s3-hint = ’n Bucket in Amazon S3 of ’n diens soos dit: Backblaze B2, Cloudflare R2, Wasabi, MinIO, Garage. Hoard hou lêers daar.
locations-s3-title = S3-berging
locations-s3-hint = 'n Ligging by s3://bucket-name is 'n bucket in hierdie diens: AWS, of enige S3-versoenbare een (Backblaze B2, Cloudflare R2, Wasabi, MinIO, Garage op 'n NAS).
locations-bucket = Bucket
locations-bucket-hint = Die naam van ’n bucket wat reeds bestaan. Die sleutels hierbo moet dit kan lys, lees en skryf.
locations-s3-endpoint = Adres
locations-s3-endpoint-placeholder = Leeg vir AWS; bv. https://s3.eu-central-003.backblazeb2.com
locations-s3-region = Streek
locations-s3-access-key = Toegangsleutel-ID
locations-s3-secret-key = Geheime toegangsleutel
locations-s3-headers = Ekstra kopreëls
locations-s3-headers-placeholder = Name=value, een per reël (vir Cloudflare Access, byvoorbeeld)
locations-s3-kept = Gestoor (tik om te vervang)
locations-s3-secrets = Die sleutels en kopreëls word saam met die bediener se instellings bewaar en nooit weer gewys nie.
locations-s3-secrets-desktop = Die sleutels en kopreëls word in hierdie rekenaar se sleutelring bewaar en nooit weer gewys nie.
locations-s3-saved = S3-berging gestoor
locations-s3-save-failed = Kon nie S3-berging stoor nie
locations-add-more = Voeg 'n ligging by…

## IssuesPanel.vue

issues-failed = { $what }: { $error }
issues-load-failed = Kon nie Probleme laai nie
issues-started =
    { $count ->
        [one] Weer begin.
       *[other] { $count } dinge weer begin.
    }
issues-retry-failed = Kon nie weer probeer nie
issues-dismiss-failed = Kon nie wegwys nie
issues-dismiss-all-title = Wys al { $count } weg?
issues-dismiss-all-body = “{ $title }” word skoongemaak. Enigiets wat weer verkeerd loop, word weer gelys.
issues-dismiss-all = Wys almal weg
issues-just-now = so pas
issues-minutes-ago = { $mins } min gelede
issues-hours-ago = { $hours } h gelede
issues-loading = Laai…
issues-none = Niks het verkeerd geloop nie.
issues-action-all = { $action } almal
issues-open-asset = Maak dit oop
issues-open-pack = Wys die pak
issues-open-locations = Biblioteekliggings
issues-where-before = in
issues-where-after = { "" }
issues-times =
    { $count ->
        [one] { $count } keer
       *[other] { $count } keer
    }
issues-starting = Begin…
issues-dismiss-named = Wys { $title } weg
issues-dismiss = Wys weg
issues-show-fewer = Wys minder
issues-show-all = Wys al { $count }
issues-not-listed = Nog { $count } word nie gelys nie.

## archive.ts

archive-anyway = Argiveer in elk geval
archive-failed = Kon nie argiveer nie: { $error }
archive-undo = Ontdoen
archive-restore-failed = Kon nie herstel nie: { $error }
archive-count-packs-and-assets =
    { $packs ->
        [one] { $packs } pak
       *[other] { $packs } pakke
    } en { $assets ->
        [one] { $assets } bate
       *[other] { $assets } bates
    }
archive-count-packs =
    { $packs ->
        [one] { $packs } pak
       *[other] { $packs } pakke
    }
archive-count-assets =
    { $assets ->
        [one] { $assets } bate
       *[other] { $assets } bates
    }
archive-count-nothing = niks

## ArchiveView.vue

archive-load-failed = Kon nie die argief laai nie: { $error }
archive-warning-with-uses = { $uses } { $body }
archive-restored = { $what } herstel
archive-purged = { $what } vir altyd uitgevee
archive-purge-failed = Kon nie uitvee nie: { $error }
archive-purge-title = Vee { $name } vir altyd uit?
archive-purge-pack-body =
    Sy { $count ->
        [one] { $count } bate
       *[other] { $count } bates
    } en { $size } se lêers gaan ook weg, behalwe lêers wat 'n ander pak deel. Dit kan nie ontdoen word nie.
archive-purge = Vee vir altyd uit
archive-purge-asset-body = Sy lêer word vrygestel tensy 'n ander bate dit deel. Dit kan nie ontdoen word nie.
archive-empty-title = Maak die argief leeg?
archive-empty-body = { $what } sal vir altyd uitgevee word, en hul lêers vrygestel. Dit kan nie ontdoen word nie.
archive-empty = Maak argief leeg
archive-title = Argief
archive-intro = Geargiveerde pakke en bates is uit soektogte, die tellings en die etiketlys. Herstel hulle, of vee hulle vir altyd uit om hul spasie vry te stel.
archive-loading = Laai…
archive-is-empty = Die argief is leeg
archive-is-empty-hint = Argiveer 'n pak of 'n bate en dit wag hier totdat jy dit herstel of vir altyd uitvee.
archive-packs = Pakke
archive-assets = Bates
archive-asset-count =
    { $count ->
        [one] { $count } bate
       *[other] { $count } bates
    }
archive-archived = { $when } geargiveer
archive-from = uit { $pack }
archive-restore = Herstel
archive-show-more = Wys meer ({ $count } oor)

## mine.ts

projects-favorite-add-failed = Kon nie by jou gunstelinge voeg nie: { $error }
projects-favorite-remove-failed = Kon nie uit jou gunstelinge haal nie: { $error }
projects-save-search-failed = Kon nie die soektog stoor nie: { $error }
projects-forget-search-failed = Kon nie { $name } verwyder nie: { $error }
projects-change-search-failed = Kon nie { $name } verander nie: { $error }

## projects.ts

projects-list-and = { $items } en { $last }
projects-list-separator = ,{ " " }
projects-use = { $name } ({ $files })
projects-use-more = nog { $count }
projects-other =
    { $count ->
        [one] { $count } ander projek
       *[other] { $count } ander projekte
    }
projects-usage-title-one = { $name } gebruik dit
projects-usage-title = { $count } projekte gebruik dit
projects-usage-body-one = Gebruik in { $list }: sy volgende hoard sync haal hulle uit.
projects-usage-body = Gebruik in { $list }: elkeen se volgende hoard sync haal hulle uit.

## uploader.ts

upload-network-error = netwerkfout
upload-no-reply = geen antwoord ná { $seconds } s nie
upload-retrying = Probeer { $what } weer ({ $attempt } van { $attempts }): { $error }
upload-gave-up = { $what }: { $error } ná { $attempts } pogings
upload-failed-plain = misluk
upload-already-imported = reeds ingevoer
upload-part-failed = oplaai het misluk ({ $status })
upload-batch = bondel van { $count } lêers
upload-batch-failed = bondel het misluk ({ $status })
upload-finish = voltooi oplaai

## UploadQueue.vue

upload-eta-seconds = { $s } s oor
upload-eta-minutes = { $min } min oor
upload-eta-hours = { $h } h oor
upload-queue = Invoere
upload-importing = Voer { $count } pakke in
upload-bytes-of = { $sent } van { $total }
upload-rate = { $size }/s
upload-waiting = Wag
upload-unpacking = Opgelaai, pak nou uit
upload-already = Reeds in die biblioteek
upload-stopped = Gestop
upload-files-of = { $done } van { $total } lêers
upload-resumed = hervat, { $size } was reeds daar
upload-skipped = Presies hierdie lêers is reeds as “{ $name }” ingevoer, dus is hulle oorgeslaan.
upload-error = { $error }. Jou vordering word gehou: probeer weer, of laat later dieselfde lêers weer val.
upload-retry = Probeer weer
# $name is the pack the library has already that these files go into.
upload-update = Werk “{ $name }” by
upload-copy = Voer in as 'n kopie
# $name is the pack the library has already that the upload goes into.
upload-into = Gaan in “{ $name }” in, wat reeds in die biblioteek is: nuwe lêers word bygevoeg en veranderde lêers vervang.
upload-own-pack = Maak dit 'n eie pak
upload-dismiss = Wys weg
upload-cancel = Kanselleer
upload-minimize = Minimeer
upload-expand = Wys invoere
upload-pill = Voer { $count } in · { $percent }%
upload-pill-stopped = Gestop: { $count }
upload-interrupted = Onderbreek
upload-resume = Hervat
upload-resume-all = Hervat almal
upload-resume-hint-folder = Kies weer dieselfde vouer, of los dit op die bladsy, om voort te gaan waar dit gestop het.
upload-resume-hint-file = Kies weer dieselfde lêer, of los dit op die bladsy, om voort te gaan waar dit gestop het.
upload-not-same = Dit is nie dieselfde lêers nie, so niks is hervat nie.
upload-permission-denied = Die blaaier is nie toegelaat om die lêers weer te lees nie. Kies hulle eerder.

## PacksView.vue

packs-rename-failed = Kon nie hernoem nie: { $error }
packs-collection-deleted = Versameling { $name } uitgevee
packs-delete-failed = Kon nie uitvee nie: { $error }
packs-status-uploading = Laai op (lêers tot dusver ontvang)
packs-status-ingesting = Pak uit en etiketteer
packs-status-analyzing = LLM etiketteer
packs-status-ready = Gereed
packs-status-failed = Misluk
packs-retag-failed = Kon nie her-etikettering begin nie: { $error }
packs-read-files-failed = Kon nie die pak se lêers lees nie: { $error }
packs-context-load-failed = Kon nie die pak se winkelbesonderhede laai nie: { $error }
packs-undo-store-failed = Kon nie die winkelbladsy afhaal nie: { $error }
packs-context-save-failed = Kon nie winkelbesonderhede stoor nie: { $error }
packs-unreal-load-failed = Kon nie die Unreal-omskakelingstatus laai nie: { $error }
packs-unreal-discard-title = Gooi die oorspronklikes weg?
packs-unreal-discard-body = Die oorspronklike .uasset-lêers in { $name } verdwyn sodra hulle omgeskakel is. Data wat net Unreal gebruik, soos materiaalgrafieke, gaan vir altyd verlore.
packs-unreal-discard-confirm = Skakel om en gooi weg
packs-unreal-convert-failed = Kon nie die omskakeling begin nie: { $error }
packs-unreal-fact-converted = { $done } uit Unreal omgeskakel
packs-unreal-fact-packages =
    { $left ->
        [one] { $left } Unreal-pakket
       *[other] { $left } Unreal-pakkette
    }
packs-unreal-fact-both = { $done } uit Unreal omgeskakel, { $left } steeds pakkette
packs-thumbs-canceled = Gekanselleer ná { $done } van { $total }
packs-thumbs-drew =
    { $count ->
        [one] { $count } model geteken
       *[other] { $count } modelle geteken
    }
packs-thumbs-result =
    { $improved ->
        [one] { $lead }: { $improved } duimnael vervang.
       *[other] { $lead }: { $improved } duimnaels vervang.
    }
packs-thumbs-result-failed =
    { $improved ->
        [one] { $lead }: { $improved } duimnael vervang, { $failed } kon nie geteken word nie.
       *[other] { $lead }: { $improved } duimnaels vervang, { $failed } kon nie geteken word nie.
    }
packs-archived = { $name } en sy { $count } bates geargiveer
packs-blobs-bad = { $count } lêers het hul laaste integriteitstoets gedruip.
packs-collections = Versamelings
packs-browse-named = Blaai deur { $name }
packs-collection-name = Versamelingnaam
packs-save = Stoor
packs-cancel = Kanselleer
packs-assets =
    { $count ->
        [one] { $count } bate
       *[other] { $count } bates
    }
packs-updated = Bygewerk { $date }
packs-collection-download = Laai af (.zip)
packs-collection-credits = Erkennings
packs-collection-credits-title = Wie die pakke gemaak het waaruit hierdie bates kom, hul lisensies en die erkenningsreëls waarvoor hulle vra
packs-rename = Hernoem
packs-delete = Vee uit
packs-packs = Pakke
packs-empty = Nog geen pakke nie. Laat val 'n zip of 'n vouer enige plek op hierdie bladsy om een by te voeg.
packs-find = Vind 'n pak
packs-find-placeholder = Vind 'n pak volgens naam, winkel, lisensie of etiket
packs-sort = Volgorde
packs-sort-new = Nuutste eerste
packs-sort-old = Oudste eerste
packs-sort-size = Grootste eerste
packs-sort-assets = Meeste bates eerste
packs-sort-count = Aantal bates
packs-sort-smallest = Kleinste eerste
packs-sort-fewest = Minste bates eerste
packs-with-kind = Pakke met
packs-kind-any = Enige soort
packs-count =
    { $count ->
        [one] { $count } pak
       *[other] { $count } pakke
    }
packs-state = Status
packs-state-any = Enige status
packs-state-working = Word aan gewerk
packs-state-failed = Misluk
packs-state-untagged = Nog nie beskryf nie
packs-state-unlicensed = Geen lisensie aangeteken nie
packs-store = Winkel
packs-store-any = Enige winkel
packs-store-from = Van { $store }
packs-store-none = Geen winkelbladsy nie
packs-shown-of = { $shown } van { $total }
packs-clear = Maak skoon
packs-no-match = Geen pakke pas nie.
packs-clear-all = Maak die soektog en filters skoon
packs-pack-name = Paknaam
packs-thumbs-drawing = Teken duimnaels in hierdie blaaier…
packs-thumbs-drawing-count = Teken duimnaels in hierdie blaaier: { $done } van { $total }…
packs-thumbs-stopped = Gestop: { $error }
packs-thumbs-none = Elke model hier het reeds 'n duimnael wat met al sy teksture geteken is.
packs-dismiss = Wys weg
packs-license = Lisensie: { $license }
packs-license-tier = Lisensie: { $license } ({ $tier })
packs-license-not-found = nie gevind nie
packs-from-before = Van
packs-from-after = { "" }
packs-added = Bygevoeg { $date }
pack-panel-label = Oor hierdie pak
pack-panel-hide = Versteek die pak se besonderhede
pack-cover-previous = Vorige prent
pack-cover-next = Volgende prent
pack-cover-picture = Prent { $n } van { $count }
pack-panel-kinds = Wat is daarin
pack-panel-all = Alle pakke
packs-download = Laai pak af (.zip)
packs-store-details = Winkelbesonderhede
packs-more-named = Meer aksies vir { $name }
packs-more = Meer
# The small button on a pack's card that opens its details beside the cards. $name is the pack's name.
packs-about-named = Oor { $name }
# A notice above the packs when background work stopped because the server's disk filled up.
packs-paused-disk = Invoere is onderbreek: die skyf is vol
# The same notice when the server ran out of memory.
packs-paused-memory = Invoere is onderbreek: die bediener se geheue is op
packs-paused-cache = Invoere is onderbreek: Hoard se kas het sy limiet bereik
packs-paused-cache-what = Wat gewag het, bly in die tou en begin vanself weer sodra die kas weer onder sy limiet is. As werk halfpad gestop is, verhoog die limiet in Instellings → Werkverrigting, of maak plek, en hervat dan.
packs-paused-what = Wat gewag het, bly in die tou en gaan voort waar dit opgehou het. Maak plek, en hervat dan.
packs-paused-resume = Hervat
packs-rename-more = Hernoem…
packs-retag-rules = Laat vanlyn etiketteerder weer loop
packs-retag-llm = Laat LLM-etiketteerder weer loop
packs-make-thumbs = Maak duimnaels in hierdie blaaier
packs-make-thumbs-title = Maak elke model een vir een buite sig in 'n 3D-kyker oop, en gebruik sy prent as die duimnael waar dit beter is as die bediener s'n
packs-make-thumbs-title-desktop = Maak elke model een vir een buite sig in 'n 3D-kyker oop, en gebruik sy prent as die duimnael waar dit beter is as die een wat Hoard gemaak het
packs-read-files = Lees die pak se lêers weer
packs-credits = Laai erkennings af
packs-credits-title = CREDITS.md: wie die pak gemaak het, sy lisensie en die erkenningsreël waarvoor dit vra
packs-unreal-open = Skakel Unreal-inhoud om…
packs-archive = Argiveer pak
packs-unreal-intro = Hoard lees Unreal-pakkette self en stoor wat daarin is as gewone lêers: teksture as PNG of EXR, klanke as WAV, materiale as JSON. Die omgeskakelde lêer neem die pakket se plek in, en behou sy etikette, skakels en versamelings.
packs-unreal-converted =
    { $count ->
       *[other] omgeskakel
    }
packs-unreal-converted-kept =
    { $count ->
       *[other] omgeskakel, { $kept } met die oorspronklike behou
    }
packs-unreal-pending =
    { $count ->
       *[other] nog nie na gekyk nie
    }
packs-unreal-needs-editor =
    { $count ->
       *[other] wag vir Unreal Editor
    }
packs-unreal-unsupported =
    { $count ->
       *[other] sonder 'n algemene formaat
    }
packs-unreal-failed =
    { $count ->
       *[other] misluk
    }
packs-unreal-reasons = Waarom pakkette oorbly
packs-unreal-editor-before = Mase en animasies het Unreal Editor nodig. Op 'n masjien met Unreal geïnstalleer, voer uit
packs-unreal-editor-command = hoard unreal-worker --editor <pad na UnrealEditor-Cmd>
packs-unreal-editor-after = ; dit voer hulle as FBX uit en laai die resultate hier op.
packs-unreal-discard = Gooi die oorspronklike .uasset-lêers weg sodra hulle omgeskakel is
packs-unreal-discard-hint = Stel die spasie vry. Data wat net Unreal gebruik, soos materiaalgrafieke, gaan verlore.
packs-unreal-drop = Vee pakkette sonder 'n algemene formaat uit
packs-unreal-drop-hint = Blueprints, vlakke en ander bates wat net die enjin gebruik.
packs-unreal-convert = Skakel om
packs-context-hint-before = Waar die pak vandaan kom en wat die verkoper daaroor sê. Die LLM-etiketteerder lees dit saam met elke lêer, so 'n winkelbeskrywing soos "120 ys- en vuurspreuke" help dit om
packs-context-hint-after = { " " }te benoem.
packs-store-auto = Outomaties gevind: die pak noem self hierdie bladsy.
packs-store-not-this = Nie hierdie een nie
packs-lookup-label = Soek in die winkels na
packs-lookup-placeholder = Die pak se naam in die winkel
packs-lookup-searching = Soek tans…
packs-lookup-search = Soek winkels
packs-lookup-hide = Versteek
packs-lookup-clues = Uit die pak se lêers: { $clues }.
packs-lookup-also = Het ook gesoek na { $queries }.
packs-lookup-quoted = “{ $query }”
packs-lookup-nothing = Niks op Fab, itch.io, Kenney of OpenGameArt lyk daarna nie. Probeer minder of ander woorde.
packs-lookup-use = Gebruik
# Clicking Use on a store match lays it out field by field: what Store details has now beside what the store says,
# each with a checkbox to take it or leave it.
packs-review-now = Nou
packs-review-store = Van die winkel
packs-review-same = Dieselfde
packs-review-read-page = Word van die bladsy gelees wanneer jy stoor
packs-review-take =
    { $count ->
        [one] Vul { $count } veld in
       *[other] Vul { $count } velde in
    }
packs-lookup-searched = Gesoek { $date }.
packs-lookup-again = Soek weer
packs-lookup-again-after = .
packs-lookup-unreachable = Kon hierdie keer nie { $stores } bereik nie.
packs-lookup-also-look = Kyk ook op
packs-lookup-links-and = { " " }en{ " " }
packs-lookup-browser-only = (hulle kan net in jou blaaier deursoek word); plak die bladsy se adres hieronder.
packs-lookup-open = Vind in winkels…
packs-store-placeholder = Fab, itch.io, Humble Bundle…
packs-seller = Verkoper
packs-seller-placeholder = Wie dit gemaak het
packs-license-label = Lisensie
packs-license-placeholder = Fab Standard License, CC BY 4.0…
packs-license-tier-label = Lisensievlak
packs-license-tier-placeholder = Persoonlik, Professioneel…
# A checkbox under the license: on Save, the pack's assets with a license of their own go by the pack's instead.
packs-own-licenses =
    { $count ->
        [one] { $count } bate het sy eie lisensie: laat dit ook die pak se lisensie volg
       *[other] { $count } bates het hul eie lisensie: laat hulle ook die pak se lisensie volg
    }
packs-store-page = Winkelbladsy
packs-store-text = Beskrywing van die winkel
packs-store-text-placeholder = Plak die lysteks, of laat leeg om dit van die winkelbladsy af te haal.
packs-store-text-fetch = Stoor haal die beskrywing van die winkelbladsy af.
packs-readme = README in die pak gevind
packs-save-retag = Stoor en laat LLM-etiketteerder weer loop

## AssetDetail.vue

asset-lazy-3d-viewer = die 3D-kyker
asset-lazy-text = die teks
asset-lazy-text-viewer = die tekskyker
asset-lazy-image-viewer = die prentkyker
asset-lazy-material-preview = die materiaalvoorskou
asset-lazy-material-viewer = die materiaalkyker
asset-lazy-sprite-player = die sprite-speler
asset-lazy-sheet-view = die sprite-bladkyker
asset-rel-texture = tekstuur
asset-rel-buffer = geometriedata
asset-rel-material = materiaallêer
asset-rel-animation = animasie
asset-rel-library = gekoppelde lêer
asset-rel-guess = hoort waarskynlik by
asset-rel-sidecar = winkelbesonderhede
asset-rel-variant = variant
asset-rel-sprite = sprite
asset-rel-sample = klankmonster
asset-rel-options = invoeropsies
asset-role-map = kaart vir { $role }
asset-maps-count =
    { $count ->
        [one] { $count } kaart
       *[other] { $count } kaarte
    }
asset-needs = Benodig
asset-animations = Animasies
asset-sprites = Sprites
asset-used-by = Gebruik deur
asset-loose-sprites = Ook as aparte lêers
asset-in-sheet = In ’n spritevel
asset-other-formats = Ander formate
asset-shown-as = In die biblioteek gewys as
asset-conversion-failed = omskakeling het misluk
asset-as-converting = Skakel om…
asset-as-converting-percent = Skakel om… { $percent }%
asset-as-queued = In die tou…
asset-download = Laai af
asset-download-heading = Aflaai
asset-as-label = Laai af as
asset-as-toggle = Meer maniere om af te laai
asset-as-original = { $format } (oorspronklike formaat)
asset-as-pack-files = Die pak se eie lêers
asset-as-size = Grootte
asset-as-full-size = Volle grootte
asset-as-up-to = Tot { $size } px
asset-as-hint = Kies 'n grootte of 'n ander formaat
asset-meta-size = Grootte
asset-meta-length = Lengte
asset-meta-sample-rate = Monstertempo
asset-meta-channels = Kanale
asset-meta-mono = Mono
asset-meta-stereo = Stereo
asset-meta-bit-depth = Bisdiepte
asset-meta-bits = { $bits }-bis
asset-meta-color-space = Kleurruimte
# How a texture's engine reads its values: "sRGB" (not translated), or this: used as they are, as for roughness.
asset-meta-linear = Lineêr
asset-meta-level = Vlak
asset-meta-level-value = piek { $peak } dBFS, RMS { $rms } dBFS
asset-meta-level-clips = piek { $peak } dBFS, RMS { $rms } dBFS, knip
asset-meta-loop = Lus
asset-meta-loop-value = { $start } tot { $end }
asset-meta-playback = Afspeel
asset-meta-one-shot = Eenmalig
asset-meta-envelope = Omhulsel
asset-meta-envelope-times = aanslag { $attack }, nasleep { $tail }
asset-meta-envelope-hit = slag
asset-meta-envelope-swell = swel
asset-meta-envelope-sustained = aangehou
asset-meta-tone = Toon
asset-meta-tone-value = helderheid { $khz } kHz, geraas { $noise }%
asset-meta-pitch = Toonhoogte
asset-meta-pitch-rises =
    { $octaves ->
        [one] styg { $octaves } oktaaf
       *[other] styg { $octaves } oktawe
    }
asset-meta-pitch-falls =
    { $octaves ->
        [one] daal { $octaves } oktaaf
       *[other] daal { $octaves } oktawe
    }
asset-meta-loops-cleanly = Herhaal naatloos
asset-meta-tempo = Tempo
asset-meta-tempo-heard = sowat { $bpm } BPM, op die gehoor
asset-meta-tempo-heard-or = sowat { $bpm } BPM (of { $alt }), op die gehoor
asset-meta-key = Toonsoort
asset-meta-key-value = { $key } ({ $camelot })
asset-meta-key-heard = { $key }, op die gehoor
music-key-major = { $note } majeur
music-key-minor = { $note } mineur
asset-meta-root-note = Grondnoot
asset-meta-cue-markers = Merkers
asset-meta-library = Biblioteek
asset-meta-keywords = Sleutelwoorde
asset-meta-title = Titel
asset-meta-artist = Kunstenaar
asset-meta-album = Album
asset-meta-genre = Genre
asset-meta-made-with = Gemaak met
asset-meta-generator = Generator
asset-meta-everything-with = Wys alles met die etiket { $tag }
asset-meta-saved-with = Gestoor met
asset-meta-color-mode = Kleurmodus
asset-meta-layers = Lae
asset-meta-range = Omvang
asset-meta-hdr = HDR (voorskou is toonverwerk)
asset-meta-format = Formaat
asset-meta-large-document = Groot dokument (PSB)
asset-meta-ai = KI
asset-meta-ai-made = Met generatiewe KI gemaak
asset-meta-ai-edited = Met generatiewe KI gewysig
asset-meta-ai-how-metadata = metadata
asset-meta-ai-how-generator = generatorinstellings
asset-meta-ai-how-iptc = IPTC-digitalebrontipe
asset-meta-ai-says = { $made }, volgens sy { $how }
asset-meta-ai-by-says = { $made } ({ $by }), volgens sy { $how }
asset-meta-provenance = Herkoms
asset-meta-c2pa = Het C2PA Content Credentials
asset-meta-compression = Kompressie
asset-meta-note = Nota
asset-meta-maps = Kaarte
asset-meta-sizes =
    { $count ->
        [one] Grootte
       *[other] Groottes
    }
asset-meta-triangles = Driehoeke
asset-meta-vertices = Hoekpunte
asset-meta-meshes = Mase
asset-meta-materials = Materiale
asset-meta-animations = Animasies
asset-meta-skins = Velle
asset-meta-import-options = Invoeropsies
asset-meta-unreal-asset = Unreal-bate
asset-meta-unreal-saved-with = { $class }, gestoor met UE { $engine }
asset-meta-package = Pakket
asset-meta-cooked = Gekook (speelbou): voorskoue en bronne is verwyder
asset-meta-tiling = Teëling
asset-meta-seamless = Naatloos op albei asse
asset-meta-analysis-error = Kon nie hierdie lêer heeltemal lees nie: { $error }
asset-copy-blocked = Kon nie kopieer nie: die blaaier het dit geblokkeer
asset-save-error = Kon nie stoor nie: { $error }
asset-tag-removed = { $tag } verwyder
asset-tag-restored = { $tag } teruggesit
asset-tags-added =
    { $count ->
        [one] { $count } etiket bygevoeg
       *[other] { $count } etikette bygevoeg
    }
asset-tags-accepted =
    { $count ->
        [one] { $count } geraaide etiket behou
       *[other] { $count } geraaide etikette behou
    }
asset-reviewed = Nagegaan
asset-reviewed-on-title = Nagegaan: reëls en die KI laat sy etikette met rus. Klik om die merk af te haal (R)
asset-reviewed-off-title = Merk as nagegaan, sodat reëls en die KI sy etikette met rus laat (R)
asset-reviewed-on = As nagegaan gemerk
asset-reviewed-off = Nagegaan-merk afgehaal
# $name is an asset's name.
asset-reviewed-on-named = { $name } as nagegaan gemerk
asset-reviewed-off-named = Nagegaan-merk afgehaal van { $name }
asset-undo = Ontdoen
asset-play-error = Kon nie hierdie lêer speel nie: { $error }
asset-copied-hash = Hash gekopieer
asset-copied-toml = toml gekopieer
asset-copied-id = ID gekopieer
asset-copied-link = Skakel gekopieer
asset-origin-before = Hierdie lêer was
asset-origin-class-engine = , 'n { $class } wat deur UE { $engine } gestoor is.
asset-origin-class = , 'n { $class }.
asset-origin-engine = { " " }en is deur UE { $engine } gestoor.
asset-origin-end = { "." }
asset-origin-editor = Unreal Editor het dit op { $date } uitgevoer.
asset-origin-editor-notes = Unreal Editor het dit op { $date } uitgevoer ({ $notes }).
asset-origin-hoard = Hoard het dit op { $date } uit die pakket gelees.
asset-origin-hoard-notes = Hoard het dit op { $date } uit die pakket gelees ({ $notes }).
asset-origin-download = Laai die oorspronklike .{ $ext } af
asset-origin-discarded = Die oorspronklike pakket is ná omskakeling weggegooi.
# An asset's history, a section near the bottom of its details: each change made to it, the latest first.
history-heading = Geskiedenis
history-loading = Laai tans…
history-none = Hier is nog niks verander nie.
history-load-failed = Kon nie die geskiedenis laai nie: { $error }
# Who made a group of changes. $who is a person's name.
history-by-ai = KI
history-by-rule = 'n Reël
history-by-someone = Iemand
history-by-app = { $who } deur 'n program
history-by-assistant = { $who } deur 'n assistent
history-field-description = Beskrywing
# One change to a tag. "Kept" is a person accepting a tag the AI or a rule suggested.
history-tag-added = Etiket { $tag } bygevoeg
history-tag-removed = Etiket { $tag } verwyder
history-tag-kept = Voorgestelde etiket { $tag } behou
history-tag-changed = Etiket { $tag } verander
history-unit-joined = By { $unit } gevoeg as { $role }
history-unit-left = Uit { $unit } gehaal (was { $role })
history-unit-role = In { $unit }: { $from } → { $to }
history-unit-gone = 'n uitgevee eenheid
history-reviewed = As nagegaan gemerk
history-unreviewed = As nie nagegaan gemerk nie
# One change to a field. $field is its name (Name, Category, Rating…), $from and $to what it was and became.
history-set = { $field }: gestel op { $to }
history-cleared = { $field }: uitgevee (was { $from })
history-changed = { $field }: { $from } → { $to }
# Beside each change, for those who can edit: puts back what it was before that change.
history-revert = Ontdoen
history-revert-title = Herstel wat hierdie verandering verander het
history-reverted = Ontdoen: { $change }
history-revert-failed = Kon dit nie ontdoen nie: { $error }
asset-details = Batebesonderhede
asset-in-pack = in
asset-previous = Vorige bate
asset-next = Volgende bate
asset-favorite = Gunsteling
asset-favorite-on-title = In jou gunstelinge (F haal dit uit)
asset-favorite-off-title = Voeg by jou gunstelinge (F)
asset-share = Deel
asset-share-title = Deel 'n skakel na hierdie bate (wie dit oopmaak, meld eers by Hoard aan)
asset-layout-panel = Wys in 'n sypaneel
asset-layout-page = Wys volle bladsy
asset-layout-page-title = Wys volle bladsy: 'n groot voorskou langs die besonderhede
asset-close = Sluit besonderhede
asset-rename-title = Klik om te hernoem
asset-name = Naam
asset-views-alt = Die model uit vier rigtings
asset-inspect-aria = Inspekteer { $name } op volle skerm
asset-inspect-title = Inspekteer: zoem, teël, kanale
asset-playback-position = Afspeelposisie
asset-playback-value = { $current } van { $duration }
asset-pause = Pouseer
asset-play = Speel
asset-waveform-drawing = Teken golfvorm…
asset-waveform-skipped = Geen golfvorm vir lêers wat so groot is nie
asset-play-animation = Speel as animasie
asset-show-views = Wys die vier-aansig-blad wat die etiketteerder gesien het
measured-heading = Gemete aansigte
measured-material = Materiaal
measured-weight = Gewig
measured-front = Voorkant
measured-unknown = Nie bekend nie
measured-guessed-word = Geraai uit die woord “{ $word }” in sy naam, etikette of materiale
measured-estimated-solid = Geskat: { $volume } m³ solied × { $density } kg/m³ ({ $material })
measured-estimated-walls = Geskat: { $area } m² mure van { $wall } mm × { $density } kg/m³ ({ $material }), rofweg
measured-weight-invalid = Tik ’n gewig in kilogram, soos 2,5
measured-make-front-view = Maak die { $view } aansig die voorkant
measured-view-right = regter
measured-view-back = agter
measured-view-left = linker
measured-material-wood = Hout
measured-material-metal = Metaal
measured-material-plastic = Plastiek
measured-material-glass = Glas
measured-material-ceramic = Keramiek
measured-material-stone = Klip
measured-material-concrete = Beton
measured-material-fabric = Stof
measured-material-paper = Papier
measured-material-organic = Organiese materiaal
measured-material-rubber = Rubber
measured-material-leather = Leer
measured-weight-after-views = Word uitgewerk sodra die gemete aansigte geteken is
measured-front-set = Die lêer se { $side }-kant, met die hand gestel
measured-front-file = Soos die lêer dit het (+z)
measured-front-saved = Voorkant gestoor. Die aansigte draai om te pas.
measured-alt = Die model uit ses rigtings oor 'n metriese rooster: 3/4, voor, regs, agter, links en bo
measured-failed = Die gemete aansigte kon nie vir hierdie model geteken word nie.
measured-is-front = Die voorkant
measured-make-front = Maak dit die voorkant
measured-piece = Stuk
measured-whole-file = Die hele lêer
asset-palette = Kleure in die prent
asset-swatch-title = { $hex }, { $percent }% van die prent. Vind bates met hierdie kleur
asset-swatch-aria = Vind bates met { $hex }, { $percent }% van hierdie prent
asset-more-like-this = Meer soos hierdie
asset-desc-label = Jou beskrywing
asset-desc-placeholder = Wat dit is, waar jy dit sou gebruik…
asset-save = Stoor
asset-cancel = Kanselleer
asset-desc-family = Stoor na al { $count } variante
asset-desc-edit = Wysig beskrywing
asset-desc-write = Skryf 'n beskrywing
asset-desc-ai = Deur KI geskryf
asset-desc-file = Uit die lêer
asset-desc-store-before = Van die
asset-desc-store-page = { $store }-bladsy
asset-desc-store-page-unnamed = winkelbladsy
asset-desc-store-after = (die hele pak)
asset-less = Minder
asset-more = Meer
asset-tags = Etikette
asset-tag-add-label = Voeg 'n etiket by
asset-tag-add-placeholder = Voeg 'n etiket by, bv. mood:tense
asset-apply-family = Pas veranderinge op al { $count } variante toe
asset-tags-accept-all =
    { $count ->
        [one] Hou { $count } raaiskoot
       *[other] Hou al { $count } raaiskote
    }
asset-tags-accept-all-title = Hou elke etiket wat die reëls en die KI geraai het as jou eie
# Before a list of tags someone removed, which the taggers won't put back; each can be clicked to restore it.
asset-tags-rejected = Van die hand gewys:
asset-tag-restore-title = Sit { $tag } terug
asset-tags-also-under = Ook onder:
# Under the tag box: tags that assets which look like this one have and it doesn't, each added with a click.
asset-tags-from-similar = Soortgelykes het:
asset-tag-suggest-title = Voeg { $tag } by
asset-details-heading = Besonderhede
asset-field-category = Kategorie
asset-field-license = Lisensie
asset-field-source = Bron
asset-field-rating = Gradering
# Shown in place of an empty value, to fill it in.
asset-field-add = Voeg by
asset-field-new = Voeg 'n veld by
asset-field-name = Veldnaam
asset-field-value = Waarde
# After a license the asset gets from its pack rather than its own.
asset-field-from-pack = uit die pakket
asset-field-license-placeholder = Soos CC0 of CC-BY 4.0
asset-field-remove-placeholder = Leeg om dit te verwyder
# $field is a field's name, like "License".
asset-field-edit-title = Wysig { $field }
asset-field-saved = { $field } gestoor
asset-field-cleared = { $field } skoongemaak
asset-rate =
    { $count ->
        [one] { $count } ster
       *[other] { $count } sterre
    }
asset-rated =
    Gegradeer { $count ->
        [one] { $count } ster
       *[other] { $count } sterre
    }
asset-rating-clear-title = Klik weer om die gradering skoon te maak
asset-rating-cleared = Gradering skoongemaak
# An asset's rating: the star it has now, clicked again, takes it down to one fewer.
asset-rating-down-title =
    { $count ->
        [one] Klik weer vir { $count } ster
       *[other] Klik weer vir { $count } sterre
    }
asset-collections = Versamelings
asset-collection-remove = Verwyder uit { $name }
asset-collection-add-another = Voeg by nog een
asset-collection-add = Voeg by versameling
asset-units = Eenhede
asset-unit-add = Voeg by eenheid
asset-unit-add-another = Voeg by nog een
asset-unit-make = Skep 'n eenheid hiervan
asset-unit-remove = Haal dit uit { $name }
song-parts = Dele
song-part-of = Deel van
song-edit = Wysig dele
song-ungroup = Ontgroepeer
song-ungrouped = { $name } is weer aparte klanke
song-take-out = Haal { $name } uit die liedjie
song-taken-out = { $name } staan weer op sy eie
song-made = { $name } is nou een liedjie
song-change-failed = Kon nie die liedjie verander nie: { $error }
song-maybe = Hoort dalk by hierdie liedjie
song-maybe-with = Is dalk een liedjie saam met
song-maybe-note = Die name stem ooreen, maar die opnames klink nie duidelik dieselfde nie.
song-add = Voeg by
song-turn-down = Laat uit
song-field-section = Afdeling
song-field-number = Nommer
song-field-version = Weergawe
song-field-layer = Laag
song-version-placeholder = bv. instrumentaal
song-layer-placeholder = bv. tromme
song-original = Oorspronklik
song-keep-looping = Hou aan herhaal
song-next = Volgende: { $part }
song-next-title = Gaan aan wanneer hierdie herhaling van die lus klaar is
song-section-whole = Hele liedjie
song-section-intro = Intro
song-section-loop = Lus
song-section-part = Deel
song-section-transition = Oorgang
song-section-ending = Einde
song-section-outro = Outro
song-section-stinger = Stinger
asset-used-in = Gebruik in
asset-used-in-title = Wys wat { $name } het
asset-used-in-synced = { $when } gesinkroniseer
asset-maps = Kaarte
asset-show-more = Wys nog { $count }
asset-materials-heading =
    { $count ->
        [one] Materiaal
       *[other] Materiale
    }
asset-material-maps-aria = { $name }: kaarte
asset-variants = Variante ({ $count } weergawes)
asset-fit-animations = Animasies wat pas ({ $count })
asset-fit-characters = Karakters waarop dit pas ({ $count })
asset-copies = Identiese kopieë
asset-copies-note = Dieselfde grepe word een keer gestoor; hierdie pakke bevat ook hierdie lêer.
asset-near-copies = Byna-kopieë
asset-near-copies-note = Dieselfde ding in ’n ander grootte, monstertempo of formaat. Die beste kopie is gemerk.
asset-near-copies-best = Dieselfde ding in ’n ander grootte, monstertempo of formaat. Hierdie een is die beste kopie.
asset-near-best = beste
asset-unreal-converted = Uit Unreal omgeskakel
asset-piece-heading = Een stuk van ’n lêer
asset-piece-before = Hoard het dit uitgesny uit
asset-piece-after = op { $date }. Die lêer bly soos dit is, met sy ander stukke.
asset-rule-converted = Deur 'n reël omgeskakel
# Followed by the original file's name: "A conversion rule made this GLB on 3 May 2026 from tree.obj".
asset-rule-was = 'n Omskakelreël het hierdie { $format } op { $date } gemaak uit
asset-rule-kept-until = Die oorspronklike word tot { $date } gehou.
asset-rule-rebuilt = Die FLAC hou alles wat in die WAV was, sodat die WAV enige tyd presies soos dit was afgelaai of teruggesit kan word.
asset-rule-put-back = Sit die oorspronklike terug
asset-rule-put-back-title = Sit { $file } terug?
asset-rule-put-back-body = Die omgeskakelde lêer word uitgevee en die oorspronklike neem sy plek in, met sy etikette, versamelings en skakels. Die omskakelreëls los dit voortaan uit.
asset-rule-put-back-done = { $file } is terug
asset-rule-let-go = Die oorspronklike is uitgevee toe die tyd wat Instellings oorspronklikes hou, verby was.
asset-unreal-package = Uit die Unreal-pakket
asset-ue-needs-editor-before = Wag vir Unreal Editor: { $reason }. Op 'n masjien met Unreal geïnstalleer, voer
asset-ue-needs-editor-after = uit, en dit kom as FBX terug.
asset-ue-editor-path = pad na UnrealEditor-Cmd
asset-ue-unsupported = As 'n pakket gehou: { $reason }.
asset-ue-failed = Omskakeling het misluk: { $reason }
asset-recovered = Die oorspronklike .{ $ext } is binne hierdie pakket gestoor, en Hoard het dit uitgehaal.
asset-recovered-download = Laai .{ $ext } af
asset-ue-meshes-before = Mase en animasies word in Unreal se eie formaat gestoor. Skakel die pak om (pakbladsy, Meer), en voer dan
asset-ue-meshes-after = uit langs 'n Unreal Editor-installasie om FBX te kry.
asset-ue-registry-tags =
    { $count ->
        [one] { $count } bateregister-etiket
       *[other] { $count } bateregister-etikette
    }
asset-file = Lêer
asset-bytes = Grepe
asset-source = Bron
asset-path = Pad
asset-take-of = Een van { $count } grepe uit { $file }
asset-take-show-all = Wys almal
asset-path-open-folder = Sien wat nog in { $folder } is
asset-download-parts = Laai al { $count } dele af
asset-download-maps =
    { $count ->
        [one] Laai die { $count } kaart af
       *[other] Laai al { $count } kaarte af
    }
asset-download-linked =
    { $count ->
        [one] Laai af met { $count } gekoppelde lêer
       *[other] Laai af met { $count } gekoppelde lêers
    }
asset-download-only-title = Net hierdie lêer, sonder die lêers wat dit gebruik
asset-download-only = Net hierdie lêer
asset-include-animations = Sluit animasies by die .zip in
asset-include-character = Sluit die karakter { $name } in
asset-copy-toml = Kopieer hoard.toml-inskrywing
asset-copy-id = Kopieer ID
asset-actions = Meer aksies
asset-teach = Leer Hoard hierdie lêer
asset-teach-title = Beskryf hierdie winkel se lêer sodat Hoard dit lees (Instellings → Winkellêers)
asset-archive = Argiveer
asset-archive-title = Uit soektogte totdat dit herstel of vir altyd uitgevee word, vanuit die Argief

## ImageViewer.vue

image-channel-red = Rooi kanaal
image-channel-green = Groen kanaal
image-channel-blue = Blou kanaal
image-channel-alpha = Alfakanaal
image-channel-title = { $channel } ({ $key })
image-bg-checker-title = Skaakbordagtergrond (K wissel)
image-bg-black-title = Swart agtergrond (K wissel)
image-bg-gray-title = Grys agtergrond (K wissel)
image-bg-white-title = Wit agtergrond (K wissel)
image-bg-checker = skaakbordagtergrond
image-bg-black = swart agtergrond
image-bg-gray = grys agtergrond
image-bg-white = wit agtergrond
image-inspect-aria = Inspekteer { $name }
image-preview-size = voorskou { $width }×{ $height }, { $bytes }
image-preview = voorskou
image-resolution = Resolusie
image-full-title = Laai die volle { $width }×{ $height }-prent (F); om verby die voorskou in te zoem doen dit ook
image-full-loading = Laai volle resolusie…
image-full-failed = Volle resolusie het nie gelaai nie: probeer weer
image-full = Volle resolusie
image-zoom = Zoem
image-zoom-out-title = Zoem uit (−)
image-zoom-out = Zoem uit
image-zoom-in-title = Zoem in (+)
image-zoom-in = Zoem in
image-fit-title = Pas (0)
image-fit = Pas
image-actual-title = Werklike pixels (1)
image-view = Aansig
image-tile-title = Teël 3×3 om die nate na te gaan (T)
image-tile = Teël
image-channels = Kanale
image-close = Sluit (Esc)
image-failed = Hierdie prent kon nie gelaai word nie.
image-loading = Laai…
image-key-gestures = Rol of knyp om te zoem · sleep om te skuif · dubbelklik om in te zoem of te pas
image-key-tile = teël
image-key-background = agtergrond
image-key-full = volle resolusie
image-key-channels = kanale

## SpritePlayer.vue

sprite-frame-aria = { $name }, raam { $frame } van { $count }
sprite-failed = Hierdie een kan nie gespeel word nie.
sprite-loading = Laai rame…
sprite-previous = Vorige raam
sprite-next = Volgende raam
sprite-pause = Pouseer animasie
sprite-play = Speel animasie
sprite-animation = Animasie
sprite-all-frames = Alle rame
sprite-grid-title = Hoe die blad in rame gesny word
sprite-columns = Kolomme
sprite-rows = Rye
sprite-fps-aria = Rame per sekonde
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
        [one] { $count } bladsy
       *[other] { $count } bladsye
    }
sheet-animations =
    { $count ->
        [one] { $count } animasie
       *[other] { $count } animasies
    }
# The box that narrows the list of sprites by name.
sheet-find = Soek 'n sprite
# Under the list of sprites when more match than it draws.
sheet-showing = Wys { $shown } van { $total }
sheet-no-match = Geen sprite het dit in sy naam nie.
sheet-failed = Hierdie blad kan nie gelees word nie.
sheet-loading = Laai die blad…
# Under "Download as" when a sprite sheet format is picked: what the format can say, and so how the sheet comes out
# in it. Sprites are turned to fit more on a page only in formats that can say so.
sheet-note-hoard = Hoard se eie formaat: die bladsye soos hulle is, sprites enige kant toe gedraai en bygesny, met animasies en elke raam se tyd.
sheet-note-texturepacker = Sprites kloksgewys gedraai en bygesny, met animasies volgens naam, soos PixiJS en Phaser dit lees.
sheet-note-clockwise = Sprites kloksgewys gedraai en bygesny. Dit kan nie animasies hou nie: rame gaan volgens hul genommerde name.
sheet-note-libgdx = Sprites antikloksgewys gedraai en bygesny. Dit kan nie animasies hou nie: rame gaan volgens hul genommerde name.
sheet-note-godot-frames = Sprites word nooit gedraai nie en die weggesnyde rand bly as kantruimte behoue, met animasies en elke raam se tyd.
sheet-note-godot-tileset = Teëls word nooit gedraai of bygesny nie, op 'n rooster van die teëlgrootte, en beelde wat reeds op een is, bly soos hulle is.
sheet-note-grid = Elke sprite regop op sy hele doek, in selle wat almal ewe groot is, vir enigiets wat 'n blad in 'n rooster opsny.
sheet-note-frames = Elke sprite regop op sy hele doek, elkeen 'n PNG wat na hom vernoem is.

## TextViewer.vue, TextPreview.vue en text.ts

text-lang-config = Konfigurasie
text-lang-table = Tabel
text-lang-code = Kode
text-lang-script = Skrip
text-lang-text = Teks
text-copy-blocked = Kon nie kopieer nie: die blaaier het dit geblokkeer
text-read-aria = Lees { $name }
text-lines =
    { $count ->
        [one] { $count } reël
       *[other] { $count } reëls
    }
text-show-as = Wys as
text-tree-title = Opvoubare boom (T)
text-tree = Boom
text-pretty-title = Herinspring (P)
text-pretty = Netjies
text-raw-title = Soos geskryf (R)
text-raw = Rou
text-document-title = As 'n dokument (D)
text-document = Dokument
text-source-title = Die markdown soos geskryf (R)
text-source = Bron
text-page-title = Soos ’n blaaier dit uit sy gids wys, apart van Hoard gehou (P)
text-page = Bladsy
text-page-source-title = Die bladsy soos geskryf (R)
text-page-aria = { $name } as ’n bladsy
text-page-error = Kon nie hierdie bladsy oopmaak nie: { $error }
text-fold = Vou
text-expand-all-title = Vou alles oop
text-expand-all = Vou alles oop
text-collapse-all-title = Vou alles toe
text-collapse-all = Vou alles toe
text-group-text = Teks
text-wrap-title = Vou lang reëls om (W)
text-wrap = Omvou
text-copy-title = Kopieer die teks (C)
text-copied = Gekopieer
text-copy = Kopieer
text-download-title = Laai die lêer af
text-download = Laai af
text-close = Sluit (Esc)
text-truncated = Wys die eerste { $shown } van { $total }.
text-truncated-json = Wys die eerste { $shown } van { $total } (die boom het die hele lêer nodig).
text-show-all = Wys alles
text-json-error = Hierdie JSON kan nie ontleed word nie: { $error }
text-contents-aria = Inhoud van { $name }
text-loading = Laai…
text-load-error = Kon nie hierdie lêer laai nie: { $error }
text-binary = Hierdie lêer is binêr, nie teks nie, dus is daar niks om hier te lees nie. Laai dit af om dit in sy eie program oop te maak.
text-key-tree = boom
text-key-pretty = netjies
text-key-raw = rou
text-key-document = dokument
text-key-source = bron
text-key-page = bladsy
text-key-wrap = omvou
text-key-copy = kopieer
text-key-find = vind
text-key-close = sluit
text-preview-aria = Lees { $name } op volle skerm
text-preview-read = Lees

## JsonTree.vue en JsonPicker.vue

json-items =
    { $count ->
        [one] { $count } item
       *[other] { $count } items
    }
json-keys =
    { $count ->
        [one] { $count } sleutel
       *[other] { $count } sleutels
    }
json-fold = Vou toe
json-unfold = Vou oop
json-unfold-summary = Vou { $summary } oop
json-show-more = Wys nog { $count }
json-left = van { $count } oor
json-picker-more = … nog { $count }

## 3D-modelkykers (ModelInspector.vue, ModelViewer.vue, modelStage.ts)

model-viewer-failed = die 3D-kyker het nie gelaai nie ({ $error }); om die bladsy te herlaai kan dalk help
model-loading-viewer = Laai die 3D-kyker…
model-loading = Laai model…
model-show-failed = Kon nie hierdie model wys nie: { $error }
model-preview-failed = Kon nie 'n voorskou van hierdie model wys nie: { $error }
model-error-converting = die bediener skakel hierdie model nog om
model-error-converting-desktop = Hoard skakel hierdie model nog om
model-error-no-loader = Geen blaaierlaaier vir .{ $ext } nie
model-dialog = Bekyk { $name } in 3D
model-title-stats =
    { $triangles } driehoeke · { $meshes ->
        [one] { $meshes } maas
       *[other] { $meshes } mase
    } · { $materials ->
        [one] { $materials } materiaal
       *[other] { $materials } materiale
    }
model-triangles =
    { $count ->
        [one] { $count } driehoek
       *[other] { $count } driehoeke
    }
model-group-camera = Kamera
model-group-shading = Skakering
model-group-background = Agtergrond
model-group-animation = Animasie
model-group-view = Aansig
model-group-show = Wys
model-frame-title = Raam die model in (F)
model-frame = Raam in
model-reset-title = Terug na die beginaansig (R)
model-reset = Terugstel
model-turn-title = Draai stadig (A)
model-turn = Draai
model-textures-title = Teksture (T)
model-textures = Teksture
model-full-res-title = Volresolusie-teksture (H): elke tekstuurlêer soos dit is, hoe groot ook al; af: ligte voorskoue van hoogstens 2048 px
model-full-res = Volres
model-light-title = Omgewingslig (E)
model-light = Lig
model-grid-title = Vloerrooster (G)
model-grid = Rooster
model-bg-checker = Skaakbordagtergrond
model-bg-dark = Donker agtergrond
model-bg-gray = Grys agtergrond
model-bg-light = Ligte agtergrond
model-bg-env = Omgewingsagtergrond
model-bg-title = { $background } (K wissel)
model-pause-title = Pouseer (Spasie)
model-play-title = Speel (Spasie)
model-pause = Pouseer
model-play = Speel
model-animation-clip = Animasiegreep
model-animation = Animasie
model-plays-on = Speel op
model-plays-everywhere = Gebruik oral
model-plays-everywhere-title = Speel elke animasie met hierdie skelet op { $name }, ook in hul duimnaels
model-plays-everywhere-done = Animasies met hierdie skelet speel nou op { $name }. Hul duimnaels word weer geteken.
model-plays-everywhere-failed = Kon nie die karakter waarop hulle speel verander nie: { $error }
model-rest-pose = Rusposisie
model-close-title = Sluit (Esc)
model-full-screen = Volle skerm
model-open-full-screen = Maak die volskerm-3D-kyker oop
model-menu-fold = Vou die kieslys weg
model-menu-show = Wys die kieslys
model-view-prefix = Aansig:{ " " }
model-menu-render = Weergawe
model-menu-maps = Kaarte
model-menu-inspect = Inspekteer
model-mode-final = Finale weergawe
model-mode-raw = Rou weergawe
model-mode-color = Basiskleur
model-mode-roughness = Grofheid
model-mode-metalness = Metaalagtigheid
model-mode-normal = Normaal
model-mode-ao = Okklusie
model-mode-matcap = Matcap
model-mode-uv = UV-toetser
model-mode-geometry = Geometrieë
model-mode-title = { $mode } ({ $key })
model-wireframe-title = Draadraam (W), oor enige aansig
model-wireframe = Draadraam
model-info-title = Toneelinligting (I)
model-info = Toneelinligting
model-info-close = Sluit toneelinligting
model-info-close-title = Sluit (I)
model-info-geometries = Geometrieë
model-info-materials = Materiale
model-info-textures = Teksture
model-info-triangles = Driehoeke
model-info-vertices = Hoekpunte
model-info-units = Eenhede
model-info-in-meters = Grootte in meter, volgens die eenhede wat die lêer noem
model-units-m = Meter
model-units-cm = Sentimeter
model-units-mm = Millimeter
model-units-in = Duim
model-units-ft = Voet
model-units-other = 1 eenheid = { NUMBER($n, maximumSignificantDigits: 3) } m
model-units-unknown = Nie gestel nie
model-info-no-units = Hierdie formaat sê nie wat sy eenhede is nie
model-info-height = Hoogte
model-info-length = Lengte
model-info-width = Breedte
model-length-units =
    { $n ->
        [one] { NUMBER($n, maximumSignificantDigits: 3) } eenheid
       *[other] { NUMBER($n, maximumSignificantDigits: 3) } eenhede
    }
model-length-m = { NUMBER($n, maximumSignificantDigits: 3) } m
model-length-cm = { NUMBER($n, maximumSignificantDigits: 3) } cm
model-length-mm = { NUMBER($n, maximumSignificantDigits: 3) } mm
model-missing-one = Tekstuur nie gevind nie: { $name }
model-missing-some = { $count } teksture nie gevind nie: { $names }
model-missing-more = { $count } teksture nie gevind nie: { $names }…
model-missing-count = { $count } teksture nie gevind nie
model-guessed = Teksture volgens naam gepas; die lêer noem geen nie.
model-group-facing = Rigting
model-facing-turn = Draai 'n kwart
model-facing-turn-title = Draai die model 'n kwartslag antikloksgewys, van bo gesien
model-facing-tip = Kantel 'n kwart
model-facing-tip-title = Kantel die model se bokant 'n kwartslag na sy voorkant, om een wat lê regop te laat staan
model-facing-save = Gebruik vir hierdie pak
model-facing-save-title = Draai elke model in { $pack } so. Hulle duimnaels word weer geteken; aflaaie bly soos hulle gemaak is.
model-facing-undo = Ontdoen
model-facing-undo-title = Terug na hoe die pak se modelle gedraai is
model-facing-saved = Elke model in { $pack } kyk nou hierdie kant toe. Hulle duimnaels word weer geteken.
model-facing-failed = Kon nie die pak se modelle draai nie: { $error }
model-keys-mouse = Sleep om te wentel · regs-sleep om te skuif · rol om te zoem · dubbelklik om in te raam
model-key-frame = raam in
model-key-reset = terugstel
model-key-view = aansig
model-key-wireframe = draadraam
model-key-info = toneelinligting
model-key-textures = teksture
model-key-full-res = volres-teksture
model-key-light = lig
model-key-grid = rooster
model-key-background = agtergrond
model-key-play = speel
explorer-dialog = Maasverkenner: vlieg tussen die modelle in hierdie resultate
explorer-title = Maasverkenner
explorer-group-view = Aansig
explorer-true-size = Ware grootte
explorer-true-size-title = Wys elke model op sy ware grootte in meter, tot 24 m, in plaas daarvan om in sy vierkant te pas (T)
explorer-animate = Animeer
explorer-animate-title = Speel elke geanimeerde model se eerste snit (Spasie)
explorer-orbit = Wentel
explorer-orbit-title = Sleep om om die gekose model te draai in plaas daarvan om rond te kyk (O)
explorer-open = Maak oop
explorer-open-title = Maak hierdie model se besonderhede oop (Enter)
explorer-size = { $x } × { $y } × { $z } m
explorer-far = Ver kopie: { $triangles } van { $total } driehoeke, vereenvoudig in { $ms } ms
explorer-full = Laai volle detail
explorer-full-title = Laai die hele model in plaas van sy ver kopie. ’n Groot model kan ’n ruk neem, en baie geheue.
explorer-full-loading = Laai volle detail…
explorer-empty = Geen van hierdie resultate kan in 3D gewys word nie.
explorer-hud-loaded =
    { $total ->
        [one] { $loaded } van { $total } model gelaai
       *[other] { $loaded } van { $total } modelle gelaai
    }
explorer-hud-loading = { $count } word gelaai
explorer-hud-far = Ver kopieë: { $count }, ~{ $ms } ms elk
explorer-hud-far-title = Gedetailleerde modelle word geteken uit eenvoudiger kopieë wat die bediener maak. Die tyd is hoe lank die bediener gemiddeld geneem het om elkeen te vereenvoudig.
explorer-hud-memory = ~{ $mb } MB
explorer-hud-speed = Spoed { $speed } m/s
explorer-hud-fps = { $fps } fps
explorer-keys-mouse = Klik om te kies · sleep om rond te kyk · middelsleep om te skuif · Alt-sleep om te wentel · rol om te beweeg, met die regterknoppie ingehou om die spoed te verander · dubbelklik om in te pas · Sleep met links + regs om te skuif
explorer-key-fly = vlieg
explorer-key-down-up = af, op
explorer-key-faster = vinniger
explorer-key-open = maak oop
explorer-key-true-size = ware grootte
explorer-key-orbit = wentel
explorer-key-animate = animeer
explorer-key-close = maak toe

## Materiale (MaterialViewer.vue, MaterialPreview.vue, materials.ts)

material-role-base-color = Kleur
material-role-normal = Normaal
material-role-normal-dx = Normaal (DirectX)
material-role-roughness = Grofheid
material-role-gloss = Glans
material-role-metalness = Metaalagtigheid
material-role-ao = Omgewingsokklusie
material-role-orm = Okklusie, grofheid, metaal
material-role-mra = Metaal, grofheid, okklusie
material-role-rma = Grofheid, metaal, okklusie
material-role-height = Hoogte
material-role-bump = Bult
material-role-cavity = Holte
material-role-specular = Spekulêr
material-role-opacity = Ondeursigtigheid
material-role-emissive = Emissie
material-role-translucency = Deurskynendheid
material-role-base-color-name = kleur
material-role-normal-name = normaal
material-role-normal-dx-name = normaal (DirectX)
material-role-roughness-name = grofheid
material-role-gloss-name = glans
material-role-metalness-name = metaalagtigheid
material-role-ao-name = omgewingsokklusie
material-role-orm-name = okklusie, grofheid, metaal
material-role-mra-name = metaal, grofheid, okklusie
material-role-rma-name = grofheid, metaal, okklusie
material-role-height-name = hoogte
material-role-bump-name = bult
material-role-cavity-name = holte
material-role-specular-name = spekulêr
material-role-opacity-name = ondeursigtigheid
material-role-emissive-name = emissie
material-role-translucency-name = deurskynendheid
material-maps =
    { $count ->
        [one] { $count } kaart
       *[other] { $count } kaarte
    }
material-dialog = Bekyk die materiaal { $name }
material-up-to = tot { $size }
material-repeat-size = { $size } per herhaling
material-shape-sphere = Sfeer
material-shape-cube = Kubus
material-shape-plane = Vlak
material-shape-title = { $shape } ({ $key })
material-group-shape = Vorm
material-group-tiling = Teëling
material-real-title = Werklike grootte: een herhaling is { $size }, die sfeer 2 m in deursnee (T wissel)
material-repeat-title = Herhaal { $n }× (T wissel)
material-real = Werklik
material-repeat = { $n }×
material-height-title = Hoe ver die hoogtekaart die oppervlak uitdruk
material-height = Hoogte
material-height-strength = Hoogtesterkte
material-loading = Laai materiaal…
material-show-failed = Kon nie hierdie materiaal wys nie: { $error }
material-preview-failed = Kon nie 'n voorskou van hierdie materiaal wys nie: { $error }
material-group-maps = Kaarte
material-map-show = Wys die kaart vir { $map }
material-map-hide = Versteek die kaart vir { $map }
material-map-unused = Nie deur die voorskou gebruik nie
material-open-full-screen = Maak die volskerm-materiaalkyker oop
material-keys-mouse = Sleep om te wentel · regs-sleep om te skuif · rol om te zoem · klik op 'n kaart om dit af te skakel
material-key-shape = vorm
material-key-tiling = teëling
material-key-turn = draai

## theme.ts

theme-slate = Leiklip
theme-paper = Papier
theme-linen = Linne
theme-sage = Salie
theme-lilac = Sering
theme-blush = Bloos
theme-graphite = Grafiet
theme-obsidian = Obsidiaan
theme-ember = Gloed
theme-moss = Mos
theme-aubergine = Eiervrug
theme-oxblood = Osbloed
theme-sky = Lug
theme-mint = Kruisement
theme-apricot = Appelkoos
theme-lemon = Suurlemoen
theme-midnight = Middernag
theme-lagoon = Strandmeer
theme-neon = Neon
theme-light-slate-blurb = Koel blougrys
theme-light-paper-blurb = Eenvoudige neutrale grys
theme-light-linen-blurb = Warm room, amber
theme-light-sage-blurb = Sagte groen
theme-light-lilac-blurb = Ligte violet
theme-light-blush-blurb = Dowwe roos
theme-light-sky-blurb = Helder hemelsblou
theme-light-mint-blurb = Koel akwa-kruisement
theme-light-apricot-blurb = Sagte perske, oranje
theme-light-lemon-blurb = Ligte geel, oker
theme-dark-graphite-blurb = Neutrale grys, geen tint nie
theme-dark-slate-blurb = Blougrys
theme-dark-obsidian-blurb = Amper swart, vir OLED
theme-dark-ember-blurb = Warm houtskool, amber
theme-dark-moss-blurb = Woudgroen-swart
theme-dark-aubergine-blurb = Pruimswart, sering
theme-dark-oxblood-blurb = Wynswart, koraal
theme-dark-midnight-blurb = Diep vlootblou, hemelsblou
theme-dark-lagoon-blurb = Diep blougroen, akwa
theme-dark-neon-blurb = Byna swart, helder pienk

## texnames.ts

texnames-needs-map = Die patroon het { "{" }map{ "}" } nodig, anders kry elke kaart van 'n materiaal dieselfde naam
texnames-placeholders = Die patroon kan { "{" }name{ "}" }, { "{" }map{ "}" } en { "{" }size{ "}" } gebruik
texnames-bad-characters = Name kan nie < > : " / \ | ? of * bevat nie
texnames-no-suffix = Gee kaarte vir { $role } 'n agtervoegsel
texnames-bad-suffix = Die agtervoegsel van kaarte vir { $role } kan nie < > : " / \ | ? of * bevat nie
texnames-slot-no-suffix = Gee “{ $slot }” 'n agtervoegsel
texnames-slot-bad-suffix = Die agtervoegsel vir “{ $slot }” kan nie < > : " / \ | ? of * bevat nie
texnames-ending-missing = Elke eie einde het die einde nodig waarna gesoek moet word
texnames-ending-bad = Eie eindes kan nie < > : " / \ | ? of * bevat nie
texnames-ending-twice = { $ending } is twee keer in jou eindes
texnames-slot-metallic-roughness = Metaal en grofheid
texnames-slot-specular-color = Spekulêre kleur
texnames-slot-specular-glossiness = Spekulêr en glans
texnames-slot-clearcoat = Vernislaag
texnames-slot-clearcoat-roughness = Grofheid van vernislaag
texnames-slot-clearcoat-normal = Normaal van vernislaag
texnames-slot-sheen-color = Kleur van fluweelglans
texnames-slot-sheen-roughness = Grofheid van fluweelglans
texnames-slot-transmission = Deurlating
texnames-slot-thickness = Dikte
texnames-slot-diffuse-transmission = Diffuse deurlating
texnames-slot-diffuse-transmission-color = Kleur van diffuse deurlating
texnames-slot-iridescence = Irisering
texnames-slot-iridescence-thickness = Dikte van irisering
texnames-slot-anisotropy = Anisotropie

## storeFormats.ts

storefiles-field-title = Titel
storefiles-field-title-hint = Die lysinskrywing se presiese titel. Dit benoem die pak, en sonder dit word die lêer oorgeslaan.
storefiles-field-seller = Verkoper
storefiles-field-seller-hint = Wie dit gemaak het of verkoop.
storefiles-field-license = Lisensie
storefiles-field-license-hint = Soos die lêer dit skryf, bv. CC-BY-4.0.
storefiles-field-url = Winkelbladsy
storefiles-field-url-hint = Die lysinskrywing se adres, wat met http:// of https:// begin.
storefiles-field-words = Etikette
storefiles-field-words-hint = Woorde om dit mee te etiketteer. Kommageskeide waardes word verdeel.
storefiles-field-type = Soort
storefiles-field-type-hint = Wat dit is, soos “3D model” of “surface”. Ook 'n etiket.
storefiles-field-colors = Kleure
storefiles-field-colors-hint = Sy kleure, as color:-etikette.
storefiles-field-id = Winkel-ID
storefiles-field-id-hint = Die winkel se ID daarvoor: letters, syfers, _ of -.
storefiles-field-origin = Herkoms
storefiles-field-origin-hint = Waar dit gemaak of geskandeer is, vir die beskrywing.
storefiles-field-size = Grootte
storefiles-field-size-hint = Hoe groot dit is, in woorde, vir die beskrywing.
storefiles-field-title-name = titel
storefiles-field-seller-name = verkoper
storefiles-field-license-name = lisensie
storefiles-field-url-name = winkelbladsy
storefiles-field-words-name = etikette
storefiles-field-type-name = soort
storefiles-field-colors-name = kleure
storefiles-field-id-name = winkel-ID
storefiles-field-origin-name = herkoms
storefiles-field-size-name = grootte

## StoreFormatsPanel.vue

storefiles-load-failed = Kon nie die winkellêerformate laai nie: { $error }
storefiles-remove-title = Verwyder { $name }?
storefiles-remove-body = { $file } word uit die datavouer uitgevee. Pakke wat reeds daarmee gelees is, behou wat dit gelees het.
storefiles-remove = Verwyder
storefiles-removed = { $name } verwyder.
storefiles-remove-failed = Kon nie { $name } verwyder nie: { $error }
storefiles-unread = Lêers wat Hoard nie lees nie
storefiles-loading = Laai…
storefiles-unread-none = Geen: geen lêer in die biblioteek lyk soos een van 'n ongeleesde winkel nie.
storefiles-unread-what = Lêers in meer as een pak, of benoem soos 'n winkel s'n, wat geen formaat lees nie.
storefiles-unread-packs =
    { $count ->
        [one] { $count } pak
       *[other] { $count } pakke
    }
storefiles-unread-example = bv. { $pack }
storefiles-teach = Leer Hoard hierdie lêer
storefiles-formats = Formate
storefiles-formats-what = Joune word eerste probeer en neem die plek in van 'n ingeboude een met dieselfde naam.
storefiles-dir-before = Hulle word gehou in
storefiles-dir-after = .
storefiles-yours = Joune
storefiles-built-in = Ingebou
storefiles-edit = Wysig
storefiles-start-from = Begin hiervan

## TagsPanel.vue

tags-load-failed = Kon nie die etikette laai nie: { $error }
tags-rename-title = Hernoem { $tag }?
tags-merge-title = Voeg { $count } etikette saam?
tags-rename-body = Sy { $count } bates kry eerder { $into }, en die etiketteerders gebruik die nuwe naam van nou af.
tags-merge-body = { $tags } word { $into } op tot { $count } bates. Die etiketteerders gebruik { $into } van nou af.
tags-rename = Hernoem
tags-merge = Voeg saam
tags-merged =
    { $count ->
        [one] { $count } bate nou met { $into } geëtiketteer
       *[other] { $count } bates nou met { $into } geëtiketteer
    }
tags-merge-failed = Kon nie saamvoeg nie: { $error }
tags-forget-failed = Kon dit nie verander nie: { $error }
tags-find = Vind etikette
tags-find-placeholder = Vind etikette, bv. rock of set:
tags-sort = Volgorde
tags-sort-count = Meeste gebruik
tags-sort-name = A–Z
tags-count =
    { $count ->
        [one] { $count } etiket
       *[other] { $count } etikette
    }
tags-count-more = { $count }+ etikette
tags-what = Kies etikette wat dieselfde beteken en voeg hulle saam, of kies een om dit te hernoem.
tags-new-name = Nuwe naam
tags-merge-into = Voeg saam in
tags-saved-as-before = Gestoor as
tags-saved-as-after = { "" }
tags-cancel = Kanselleer
tags-loading = Laai…
tags-none = Geen etikette nie.
tags-none-containing = Geen etikette wat “{ $text }” bevat nie.
tags-browse-title = Blaai deur bates met die etiket { $tag }
tags-browse = Blaai
tags-merged-heading = Saamgevoegde etikette
tags-merged-what = Wanneer die etiketteerders met een van hierdie ou name vorendag kom, kry die bate die etiket waarin dit saamgevoeg is.
tags-allow-old = Laat die ou naam weer toe
tags-lookalike-heading = Etikette wat eenders lyk
tags-lookalike-what = 'n Meervoud, dieselfde woorde aanmekaar, een letter verkeerd, of 'n woord wat ook 'n etiket met 'n naamruimte is (red en color:red). Saamsmelt hou die naam wat meer gebruik word, of die een met die naamruimte, en die etiketteerders gebruik dit voortaan.
tags-lookalike-merge-title = Smelt { $other } saam met { $keep }
tags-lookalike-apart = Verskillend
tags-lookalike-apart-title = { $a } en { $b } beteken verskillende dinge: hou op om voor te stel dat hulle saamgesmelt word
tag-page-alias-remove = Vergeet die ou naam { $alias }: die etiketteerders mag dit weer gee in plaas van { $tag }
# A tag's own page, above the results while that one tag is browsed. How many assets have it.
tag-page-count =
    { $count ->
        [one] { $count } baat
       *[other] { $count } bates
    }
# Old names merged into the tag ($names, separated by commas).
tag-page-aliases =
    { $count ->
        [one] Ou naam: { $names }
       *[other] Ou name: { $names }
    }
tag-page-aliases-label =
    { $count ->
        [one] Ou naam:
       *[other] Ou name:
    }
# Browsing a tag that was merged into another.
tag-page-merged = { $tag } is saamgevoeg met { $into }.
tag-page-show = Wys { $tag }
# Shown to people who edit when the tag says nothing yet; clicking it lets them write what it means.
tag-page-describe = Sê wat hierdie etiket beteken…
tag-page-describe-label = Wat hierdie etiket beteken
tag-page-describe-placeholder = Waarvoor dit is, wat daaronder hoort. Enter stoor.
tag-page-describe-edit = Klik om te verander
tag-page-description-saved = Wat die etiket beteken, is gestoor
# The tag's picture: one of its assets stands for it.
tag-page-picture = Kies 'n prent vir hierdie etiket
tag-page-picture-help = Kies een van sy bates om dit voor te stel
tag-page-picture-nothing = Geen van die bates wat gewys word het 'n prent nie.
tag-page-picture-none = Geen prent
tag-page-picture-saved = Prent gestel
tag-page-picture-removed = Prent verwyder
tag-page-rename = Hernoem…
tag-page-rename-title = Gee dit 'n nuwe naam, of die naam van 'n ander etiket om dit daarmee saam te voeg
tag-page-rename-label = Nuwe naam
tag-page-save-failed = Kon nie die etiket stoor nie: { $error }
# Above a tag's name on its page: the broader tags it goes under, each a link.
tag-page-under = Onder
tag-page-parent-add = Plaas onder…
tag-page-parent-add-title = Plaas hierdie etiket onder 'n breër een: as jy daardie een soek, vind jy ook hierdie
tag-page-parent-placeholder = 'n Breër etiket, soos voertuig
# The × beside a broader tag on a tag's page.
tag-page-parent-remove = Haal { $tag } van onder { $parent } af
tag-page-parent-saved = { $tag } is nou onder { $parent }
tag-page-parent-removed = { $tag } is nie meer onder { $parent } nie
# Before the narrower tags on a tag's page, each a link with how many assets have it.
tag-page-narrower = Smaller:
tag-page-narrower-title = As jy { $tag } soek, vind jy ook hierdie
# Settings → Tags: the tags put under broader ones, as a tree.
tags-tree-heading = Breër en smaller
tags-tree-what = Plaas ’n etiket onder ’n breër een, hier of op sy etiketbladsy, en ’n soektog na die breër een vind ook alles daaronder.
tags-tree-none = Niks is nog onder iets nie. Probeer motor onder voertuig plaas.
tags-tree-tag-label = Etiket om onder ’n breër een te plaas
tags-tree-tag-placeholder = ’n Etiket, soos motor
tags-tree-goes-under = gaan onder
tags-tree-parent-label = Breër etiket
tags-tree-put = Plaas onder

## LibraryStats.vue

stats-source-human = Deur mense bygevoeg
stats-source-ai = Deur KI voorgestel
stats-source-rule = Ingeboude reëls
stats-source-meta = Uit die lêers
stats-assets = Bates
stats-packs = Pakke
stats-on-disk = Op skyf
stats-duplicates-title = { $count } lêers is greep-identiese kopieë van ander en word een keer gestoor
stats-saved-dedup = Bespaar deur ontdubbeling
stats-distinct-tags = Verskillende etikette
stats-archive = In die argief
stats-load-failed = Kon nie die besonderhede laai nie: { $error }
stats-counting = Tel…
stats-as-of = Soos op { $time }
stats-updating = Word bygewerk…
stats-by-kind = Spasie volgens soort
stats-files-size = { $name }: { $count } lêers, { $size }
stats-months = Bygevoeg in die afgelope jaar
stats-month = { $month }: { $count } bates, { $size }
stats-tagging = Etikettering
stats-tagged = Geëtiketteer
stats-untagged = { $count } sonder etikette
stats-described = Beskryf
stats-described-assets = { $count } bates
stats-human-edited = Met die hand gewysig
stats-human-edited-unit =
    { $count ->
       *[other] bates
    }
stats-source-different = { $count } verskillende
stats-most-used = Meeste gebruik
stats-show-tag = Wys die { $tag }-bates
stats-file-types = Lêertipes
stats-biggest-packs = Grootste pakke
stats-browse-pack = Blaai deur { $name }
stats-largest-files = Grootste lêers
stats-open-file = Maak { $name } oop
stats-empty = Nog niks in die biblioteek nie. Voeg 'n pak by en sy syfers verskyn hier.

## HoardPanel.vue

hoard-title = Jou skat
hoard-what = Elke bate in die biblioteek is ’n stuk skat, en sy soort bepaal watter. Versamel wat nuut is om dit by jou hoop te voeg.
hoard-sign-in = Meld aan om ’n skat van jou eie te versamel.
hoard-new = Nuwe buit om te versamel: { $count }
hoard-none-new = Niks nuuts om te versamel nie.
hoard-collect = Versamel
hoard-unavailable = Hierdie blaaier kan nie die skat teken nie: { $error }
hoard-collect-failed = Kon nie stoor wat jy versamel het nie: { $error }
hoard-arcade = Arkadeskerm
hoard-full-screen = Volskerm
hoard-leave-full-screen = Verlaat volskerm
hoard-label = ’n Draak wat sy skat bewaak. Skat: { $count }
hoard-gold = Goud
hoard-gems = Edelstene
hoard-books = Boeke
hoard-weapons = Wapens
hoard-bones = Bene
hoard-tablets = Runeplate
hoard-paintings = Skilderye
hoard-potions = Drankies

## UpdatesPanel.vue

updates-saved = Hoard sal dit roep wanneer 'n bywerking gereed is
updates-saved-none = Geen adres om te roep nie
updates-save-failed = Kon nie stoor nie
updates-call-answered = Dit het { $result } geantwoord
updates-call-refused = Dit het nie die versoek aanvaar nie: { $result }
updates-call-failed = Kon dit nie roep nie
updates-called = { $when } geroep vir { $version }: { $result }
updates-called-failed = { $when } geroep vir { $version }: { $result }. Hoard probeer oor 'n uur weer.
updates-latest = Hoard { $version } is die nuutste weergawe.
updates-out = Hoard { $version } is uit.
updates-out-idle = Hoard { $version } is uit; roep binne 'n paar minute, terwyl niks aan die gang is nie.
updates-out-busy = Hoard { $version } is uit; wag totdat niks aan die gang is nie ({ $work }).
updates-busy-more = nog { $count }
updates-busy-jobs =
    { $count ->
        [one] { $count } taak wag
       *[other] { $count } take wag
    }
updates-busy-uploads =
    { $count ->
        [one] { $count } oplaai
       *[other] { $count } oplaaie
    }
updates-list-separator = ,{ " " }
updates-what = Wanneer 'n nuwe weergawe uit is, kan Hoard 'n adres roep sodra niks aan die gang is nie (geen oplaaie, take, omskakelings of instandhouding nie), sodat wat ook al sy houer bywerk dit nie halfpad deur 'n oplaai herbegin nie. Dit stuur 'n POST met die weergawe in 'n JSON-liggaam. Dit het die weergawekontrole hierbo nodig.
updates-url = Adres om te roep
updates-url-placeholder = Geen (bv. http://watchtower:8080/v1/update?container=hoard&async=true)
updates-auth = Authorization
updates-auth-saved = Gestoor (tik om te vervang)
updates-auth-placeholder = Geen (bv. Bearer my-token)
updates-remove = Verwyder
updates-save = Stoor
updates-call-now-title = Wat ook al daaraan gekoppel is, loop
updates-call-now = Roep dit nou
updates-what-calls = Wat kan dit roep?
updates-watchtower = Watchtower se HTTP-API
updates-watchtower-at = :{ " " }
updates-watchtower-with = , met{ " " }
updates-watchtower-token = { " " }en die token uit{ " " }
updates-watchtower-its = { " " }(met sy{ " " }
updates-watchtower-endpoint = { " " }eindpunt aangeskakel).
updates-portainer = 'n Portainer-webhook
updates-portainer-rest = { " " }op Hoard se stack of houer, met re-pull image aan. Die token is in die URL.
updates-script = 'n Skrip op die gasheer
updates-script-listener = { " " }agter 'n webhook-luisteraar (soos{ " " }
updates-script-runs = ) wat{ " " }
updates-script-end = { " " }uitvoer.
updates-others = Home Assistant, n8n
updates-others-rest = { " " }of enigiets anders wat 'n webhook aanvaar.
updates-poll-before = Of slaan die adres oor: 'n skrip met 'n toegangstoken kan herhaaldelik{ " " }
updates-poll-until = { " " }opvra totdat{ " " }
updates-poll-and = { " " }gestel is en{ " " }
updates-poll-after = { " " }waar is, en dan Hoard trek en herbegin.

## MaintenancePanel.vue

maintenance-load-failed = Kon nie Instandhouding laai nie
maintenance-reanalyze-title = Heranaliseer elke pak?
maintenance-reanalyze-body = Elke lêer word weer gelees, wat lank kan neem op 'n groot biblioteek; pakke wys as besig totdat dit hul beurt is. Jou eie name, etikette en notas bly.
maintenance-reanalyze-confirm = Heranaliseer
maintenance-gc-title = Vee ongebruikte lêers uit?
maintenance-gc-body = Gestoorde lêers waarna niks in die biblioteek verwys nie, word vir altyd uitgevee. Pakke in die argief behou hulle s'n.
maintenance-gc-confirm = Vee hulle uit
maintenance-start-failed = Kon nie “{ $task }” begin nie
maintenance-just-now = so pas
maintenance-minutes-ago = { $count } min gelede
maintenance-hours-ago = { $count } h gelede
maintenance-took-seconds = { $count } s
maintenance-took-minutes = { $count } min
maintenance-took-hours = { $hours } h
maintenance-loading = Laai…
maintenance-running = Loop…
maintenance-starting = Begin…
maintenance-run = Laat loop
maintenance-stop = Stop
maintenance-stopping = Stop tans…
maintenance-stop-failed = Kon nie “{ $task }” stop nie
maintenance-started = { $detail } · { $when } begin
maintenance-starting-detail = Begin
maintenance-finished = Voltooi:{ " " }
maintenance-failed = Misluk:{ " " }
maintenance-never-run = Nog nooit geloop nie
maintenance-history = Vorige lopies
maintenance-col-task = Taak
maintenance-col-finished = Voltooi
maintenance-col-took = Duur
maintenance-col-result = Resultaat
maintenance-script-before = Rugsteune en die skadetoets kan ook vanuit 'n skrip geloop word:{ " " }
maintenance-script-comma = ,{ " " }
maintenance-script-and = { " " }en{ " " }
maintenance-script-after = . Daardie lopies verskyn ook hier.

## SettingsPage.vue

settings-title = Instellings
settings-loading = Laai…
settings-find = Vind ’n instelling
settings-find-none = Geen instelling pas by “{ $query }” nie.
settings-load-failed = Kon nie die instellings laai nie: { $error }
settings-page-appearance = Voorkoms
settings-page-appearance-blurb = Taal, temas, teksgrootte en spasiëring, en wat die teëls en die boonste balk wys. Net in hierdie blaaier gestoor.
settings-page-dragon = Draak
settings-page-dragon-blurb = Jou draak se skat: elke bate in die biblioteek is ’n stuk van sy skat.
settings-page-library = Biblioteek
settings-page-library-blurb = Wat in die hoard is: hoe groot dit is, waarvan dit gemaak is, hoe dit gegroei het en hoe goed dit geëtiketteer is. Geargiveerde dinge word nie getel nie.
settings-page-copies = Byna-kopieë
settings-page-copies-blurb = Lêers wat dieselfde prent, klank of model in ’n ander grootte, monstertempo of formaat is, dié wat die meeste spasie opneem eerste. Die beste van elke stel is gemerk; niks word uitgevee nie.
copies-loading = Soek byna-kopieë…
copies-refreshing = Die biblioteek het verander sedert hierdie gevind is. Soek weer…
copies-none = Geen byna-kopieë nie: elke prent, klank en model is net een keer hier.
copies-load-failed = Kon nie byna-kopieë lys nie: { $error }
copies-sum = Stelle byna-kopieë: { $count }. Die kopieë wat nie die beste is nie, neem { $size } op.
copies-set = Stel { $n }
copies-set-wasted = { $size } in die kopieë wat nie die beste is nie
copies-more = Wys meer (nog { $count })
settings-page-tags = Etikette
settings-page-tags-blurb = Elke etiket in die biblioteek. Voeg dié saam wat dieselfde beteken, of hernoem een; die etiketteerders gebruik van dan af die nuwe naam.
settings-page-store-files = Winkellêers
settings-page-store-files-blurb = Die lêers wat winkels langs hul kuns sit, wat Hoard lees om pakke te benoem en hul makers erkenning te gee. Leer dit dié wat dit nie ken nie, en deel wat jy dit geleer het.
settings-page-locations = Biblioteekliggings
settings-page-locations-blurb = Die vouers op die bediener wat die biblioteek bevat: dié waarin Hoard lêers hou, en vouers met pakke wat dit indekseer waar hulle is.
settings-page-locations-blurb-desktop = Die vouers wat die biblioteek bevat: dié waarin Hoard lêers hou, en vouers met pakke wat dit indekseer waar hulle is.
settings-page-tools = Gereedskap
settings-page-tools-blurb = Eksterne programme wat Hoard gebruik om lêers om te skakel en te lees.
settings-page-ai = KI-etikettering
settings-page-ai-blurb = 'n KI-model benoem, beskryf en etiketteer nuwe pakke, bo en behalwe die ingeboude reëls. Sy etikette word as voorgestel gemerk.
settings-page-search-blurb = Soek prente volgens wat hulle wys en klanke volgens hoe hulle klink, nie net volgens hul name nie, en vind dinge wat in soort eenders is, nie net in kleur nie.
settings-page-search-tab = Soek
settings-page-adding = Pakke byvoeg
settings-page-adding-blurb = Wat Hoard met 'n pak doen wanneer dit bygevoeg word, behalwe om dit te lees en te etiketteer.
settings-page-downloads = Aflaaie
settings-page-downloads-blurb = Hoe lêers benoem word in wat Hoard stuur: aflaaie, zips, die hoard-hulpmiddel en KI-assistente. Lêers in die biblioteek bly soos hulle is.
settings-page-account = Rekening
settings-page-account-blurb = Jou wagwoord, die ander mense wat kan aanmeld, en toegangstokens vir skrips en ander programme.
settings-page-auth = Verifikasie
settings-page-auth-blurb = Hoe mense aanmeld: Hoard se eie rekeninge, 'n LDAP-gids, Microsoft Active Directory of 'n OAuth-verskaffer, hoe lank sessies duur, en watter groepe watter rol kry.
settings-page-connection = Verbinding
settings-page-connection-blurb = Hoe blaaiers en toepe Hoard bereik: die adres waarby dit bekend is, en HTTPS, wat sommige blaaierfunksies nodig het.
settings-page-performance = Werkverrigting
settings-page-performance-blurb = Hoe hard die bediener werk, hoe duimnaels gemaak en gehou word, en die meeste wat dit inneem.
settings-page-performance-blurb-desktop = Hoe hard Hoard werk, hoe duimnaels gemaak en gehou word, en die meeste wat dit inneem.
settings-page-issues = Probleme
settings-page-issues-blurb = Wat verkeerd geloop het met die oopmaak of verwerking van lêers: argiewe wat nie wou uitpak nie, lêers wat nie gelees kon word nie, take wat misluk het. Probeer hulle weer sodra die oorsaak reggestel is, of wys hulle weg.
settings-page-maintenance = Instandhouding
settings-page-maintenance-blurb = Rugsteun, gaan na vir skade en ruim op. Een van elk loop op 'n slag, en jy kan hierdie bladsy verlaat terwyl hulle loop.
settings-page-experimental = Eksperimenteel
settings-page-experimental-blurb = Funksies waaraan nog gewerk word, om te probeer voordat dit vir almal aan is.
experiments-what = Elkeen is af totdat jy dit hier aanskakel, en kan verander of verdwyn voordat dit vir almal aan is. Wat jy aanskakel, word net in hierdie blaaier gestoor.
experiments-none = Niks om nou te probeer nie.
experiment-far-copies = Ver kopieë in die maasverkenner
experiment-far-copies-what = Gedetailleerde modelle kom as eenvoudiger kopieë wat die bediener dadelik maak, sodat meer van ’n soektog gouer wys. As jy een kies, laai dit volledig as dit klein genoeg is; ’n groter een het ’n knoppie daarvoor.
experiment-tile-spin = Draai teëls onder die wyser
experiment-tile-spin-what = Laat die wyser ’n oomblik op ’n model of materiaal se teël rus en skuif dit dan oor: die model of bol draai saam.
news-vertex-colors-title = Hoekpunt-geverfde modelle wys hul kleure
news-vertex-colors-body = Modelle wat deur hul hoekpuntkleure (glTF se COLOR_0) geverf is, soos baie low-poly-modelle, wys nou hul verf in duimnaels en gemete aansigte in plaas van ’n wit vorm, en soek op kleur vind hulle. Duimnaels wat vroeër gemaak is, word in die agtergrond oorgeteken.
news-unreal-cache-title = Unreal se kaslêers word uitgelaat
news-unreal-cache-body = Unreal-pakke bevat dikwels Unreal Editor se kas van voorbereide data (.ddp-lêers), gigagrepe wat Unreal weer uit die pak maak. Hoard laat hulle nou uit nuwe pakke uit. Om hulle te hou, skakel Hou Unreal se kaslêers aan in Pakke byvoeg.
news-motion-2d-title = 2D-animasies beweeg op hul teëls
news-motion-2d-body = Met bewegende duimnaels aan speel Spine- en DragonBones-geraamtes, Lottie-animasies, Aseprite-lêers en spritevelle 'n kort lus terwyl jy na hul teëls wys, net soos 3D-animasies. Jou blaaier neem elkeen se lus op wanneer jy dit oopmaak, of 'n hele pak s'n met Maak duimnaels in hierdie blaaier.
news-kiwicat-options-title = Kiwicat-modelle hou hul invoeropsies
news-kiwicat-options-body = Die lêer met invoeropsies langs ’n Kiwicat-model (crate.glb.import) gaan nou saam daarmee in aflaaie en bondels. Sy besonderhede lys die opsies, en sy grootte word gewys op die skaal wat hulle stel. Gemonitorde vouers tel dit op by hul volgende skandering; opgelaaide pakke moet weer ingevoer word.
news-spine-skel-title = Speel Spine 4.2 se .skel-lêers
news-spine-skel-body = Voer die skelet saam met die atlas en beelde in. Maak die skelet se besonderhede oop om van voorkoms te verander en animasies te speel.
news-unknown-materials-title = Vind modelle wat hul materiale kort
news-unknown-materials-body = ’n Modelgleuf waarvan Hoard die materiaal nie kon vind nie, of wat ’n uitvoerder met ’n plekhouer soos lambert1 gevul het, word nou in ’n grys skaakbord geteken, soos Unreal ’n leë gleuf teken, in plaas van gewoon wit. Soek na material:unknown om hulle almal te vind.
news-db-log-limit-title = ’n Vinniger biblioteek tydens lang invoere
news-db-log-limit-body = Hoard se databasislog groei nie meer tot gigagrepe terwyl Hoard besig is nie, wat elke bladsy vertraag het. Dit word leeggemaak sodra dit ’n grootte verbygaan wat jy in Werkverrigting kan stel.
news-workers-free-memory-title = Laat geheue vir ander werk
news-workers-free-memory-body = Hoard kan meer take gelyk begin net terwyl daar geheue oor is. Stel in Werkverrigting hoeveel dit mag laat loop en hoeveel geheue vry moet wees om elke taak ná die eerste te begin: dit doen meer terwyl die rekenaar ledig is en hou terug terwyl jy dit gebruik.
news-cache-limit-title = 'n Limiet op Hoard se kas
news-cache-limit-body = Hoard se kas, Unreal Editor ingesluit, bly onder 'n limiet wat jy in Werkverrigting stel: 200 GB om mee te begin. By die limiet, of wanneer die skyf of geheue opraak, begin Hoard geen nuwe werk nie en hou alles in die tou, in plaas daarvan om pak na pak te laat misluk. Unreal-omskakelings het ook hul eie limiet daar, een op 'n slag om mee te begin.
news-songs-title = Liedjies in verskeie dele
news-songs-body = Musiek wat as 'n intro, 'n lus, 'n instrumentale weergawe of aparte lae kom, wys as een liedjie. Speel die afdelings sonder gapings, hou die lus aan die gang en wissel midde-in die liedjie van weergawe. Maak 'n verkeerde een reg in sy besonderhede, of kies klanke en groepeer hulle self.
news-unreal-materials-title = Unreal-modelle in hul eie materiale
news-unreal-materials-body = Modelle wat uit Unreal-pakkette uitgevoer is, wys hul materiale, in duimnaels en in die 3D-kyker. Elke deel dra sy eie, met blare uitgesny en rook deursigtig. Modelle wat reeds in jou biblioteek is, word vanself oorgeteken.
news-fab-licenses-title = Fab-pakke wat hulself verduidelik
news-fab-licenses-body = ’n Pak wat met JamFabSync afgelaai is, kry sy naam, verkoper, lisensie, winkelbladsy en etikette uit die Fab-inskrywing wat saam daarmee gestoor is. Voeg sy vouer ná ’n opdatering weer by en dit gaan in dieselfde pak. In ’n projek wat nie met Unreal gemaak is nie, waarsku die opdrag “hoard credits” oor pakke wat slegs vir Unreal Engine gelisensieer is.
news-tile-spin-title = { experiment-tile-spin }
news-tile-spin-body = { experiment-tile-spin-what }
settings-page-about = Oor
settings-page-about-blurb = Wat Hoard is, watter weergawe dit is, en die werk van ander waarmee dit gemaak is.
settings-the-default = die verstek
settings-default-on = aan
settings-default-off = af
settings-default-auto = outomaties
settings-option-saved = { $name }: { $value }
settings-back-to-default = Terug na die verstek
settings-save = Stoor
settings-use = Gebruik
settings-status-off = Af

## SettingsPage.vue: Voorkoms

settings-themes = Temas
settings-look-light = Lig
settings-look-dark = Donker
settings-look-group =
    { $scheme ->
        [light] Ligte tema
       *[dark] Donker tema
    }
settings-preview =
    Wys die { $preview ->
        [light] ligte
       *[dark] donker
    } tema sodat jy dit kan sien. Jy gebruik die { $used ->
        [light] ligte
       *[dark] donker
    } tema{ $system ->
        [yes] { " " }(volg die stelsel)
       *[other] { "" }
    }, en dit kom terug wanneer jy hierdie bladsy verlaat.
settings-preview-back =
    Terug na { $used ->
        [light] lig
       *[dark] donker
    }
settings-look-hint = Wissel tussen lig en donker (of volg die stelsel) vanuit die boonste balk.

## SettingsPage.vue: Gereedskap

settings-blender-what = Skakel .blend- en .abc-modelle in die agtergrond na glTF om, sodat hulle duimnaels en 'n 3D-voorskou kry. Pakke wat bygevoeg is terwyl dit af was, word omgeskakel sodra dit gereed is.
settings-blender-download = Gebruik 'n geïnstalleerde Blender, of laai Blender 4.5 LTS (omtrent 400 MB) van 'n blender.org-spieël af.
settings-ffmpeg-what = Enkodeer MP3-, OGG- en Opus-aflaaie, en lees klank wat Hoard nie self kan dekodeer nie (AAC, M4A, WMA, …).
settings-ffmpeg-download = Gebruik 'n stelsel-ffmpeg met die regte enkodeerders, of laai 'n statiese bou (omtrent 80 MB) af.
settings-tool-reset = { $tool }: terug na die verstek
settings-tool-no-download = Gebruik 'n geïnstalleerde { $tool }. Daar is geen bou om vir hierdie masjien af te laai nie, so installeer dit of gee sy pad.
settings-tool-path = { $tool }-programpad
settings-mode-off = Af
settings-mode-auto = Outomaties
settings-mode-path = Hierdie program
settings-tool-looking = Soek…
settings-tool-downloading = Laai af… vordering is in die aktiwiteitsaanwyser
settings-tool-ready = Gereed: { $detail }
settings-soundfont = MIDI-SoundFont
settings-soundfont-what = Die instrumente waarmee MIDI-lêers gespeel en omgeskakel word.
settings-soundfont-file = SoundFont-lêer
settings-soundfont-placeholder = Op die bediener gevind, of ingebou
settings-soundfont-placeholder-desktop = Op hierdie rekenaar gevind, of ingebou
settings-soundfont-default = op die bediener gevind, of ingebou
settings-soundfont-default-desktop = op hierdie rekenaar gevind, of ingebou
settings-soundfont-send = Kies ’n lêer…
settings-soundfont-sent = MIDI speel nou met { $name }

## SettingsPage.vue: Beeldsoektog

settings-clip-heading = Soek volgens wat prente wys
settings-clip-reset = Beeldsoektog: terug na die verstek
settings-clip-saved-on = Beeldsoektog: aan
settings-clip-saved-off = Beeldsoektog: af
settings-clip-what = Tik waarna jy soek (“mossy rock”, “sci-fi door”, “wooden barrel”) en prente wat dit wys, verskyn langs name wat die woorde bevat. “Meer soos hierdie” vind dinge van dieselfde soort, nie net dieselfde kleure nie.
settings-clip-toggle = Skakel beeldsoektog aan
settings-clip-hint = Gebruik Google se SigLIP 2-model, wat op hierdie bediener se verwerker loop: niks verlaat dit nie. Om dit aan te skakel laai die model ({ $size } MB) van Hugging Face af, en leer dan elke prent in die agtergrond teen lae prioriteit. Dit neem 350 tot 750 MB geheue terwyl dit werk of iemand soek. Om dit af te skakel vee die model uit en hou wat dit geleer het, vir volgende keer.
settings-clip-hint-desktop = Gebruik Google se SigLIP 2-model, wat op hierdie rekenaar se verwerker loop: niks verlaat dit nie. Om dit aan te skakel laai die model ({ $size } MB) van Hugging Face af, en leer dan elke prent in die agtergrond teen lae prioriteit. Dit neem 350 tot 750 MB geheue terwyl dit werk of jy soek. Om dit af te skakel vee die model uit en hou wat dit geleer het, vir volgende keer.
settings-clip-looking = Soek die model…
settings-clip-downloading = Laai die model af… vordering is in die aktiwiteitsaanwyser
settings-clip-ready-empty = Gereed. Prente word geleer soos pakke bygevoeg word.
settings-clip-ready-all =
    { $count ->
       *[other] Gereed: ken al { $count } prente
    }
settings-clip-learning = Gereed: leer prente, { $done } van { $total } tot dusver
settings-clip-relearning = Tot die nuwe model elke prent geleer het, gebruik soektogte wat die ou een geleer het.
settings-clip-unavailable = Kon nie die model kry nie: { $detail }. Probeer elke uur weer.
settings-clip-where = Loop op
settings-clip-here = Hierdie bediener: niks verlaat dit nie
settings-clip-here-desktop = Hierdie rekenaar: niks verlaat dit nie
settings-clip-hosted = 'n Gehoste diens
settings-clip-hosted-warning = Prente verlaat hierdie bediener. 'n Kleinkiekie van elke prent in die biblioteek, en die woorde van elke beeldsoektog, word na { $service } gestuur, wat daarvoor koste hef en dit bewaar soos sy voorwaardes bepaal.
settings-clip-hosted-warning-desktop = Prente verlaat hierdie rekenaar. 'n Kleinkiekie van elke prent in die biblioteek, en die woorde van elke beeldsoektog, word na { $service } gestuur, wat daarvoor koste hef en dit bewaar soos sy voorwaardes bepaal.
settings-clip-hosted-hint = Niks word hier afgelaai of uitgevoer nie: die diens leer elke prent, 'n bondel op 'n slag. 'n Ander diens of model leer hulle almal weer, en wat elkeen geleer het, word bewaar om terug te skakel.
settings-clip-saved-here = Beeldsoektog: loop op hierdie bediener
settings-clip-saved-here-desktop = Beeldsoektog: loop op hierdie rekenaar
settings-clip-saved-hosted = Beeldsoektog: loop op { $service }
settings-clip-hosted-unavailable = Kon nie { $service } gebruik nie: { $detail }. Probeer elke uur weer.
settings-clap-heading = Soek volgens hoe klanke klink
settings-clap-reset = Klanksoektog: terug na die verstek
settings-clap-saved-on = Klanksoektog: aan
settings-clap-saved-off = Klanksoektog: af
settings-clap-what = Tik waarna jy soek (“distant thunder”, “glassy UI blip”, “footsteps on gravel”) en klanke wat so klink, verskyn langs name wat die woorde bevat.
settings-clap-toggle = Skakel klanksoektog aan
settings-clap-hint = Gebruik LAION se CLAP-model, wat op hierdie bediener se verwerker loop: niks verlaat dit nie. Om dit aan te skakel laai die model ({ $size } MB) van Hugging Face af, en luister dan na die begin van elke klank in die agtergrond teen lae prioriteit. Dit neem tot sowat 1 GB geheue terwyl dit werk of iemand soek. Om dit af te skakel vee die model uit en hou wat dit geleer het, vir volgende keer.
settings-clap-hint-desktop = Gebruik LAION se CLAP-model, wat op hierdie rekenaar se verwerker loop: niks verlaat dit nie. Om dit aan te skakel laai die model ({ $size } MB) van Hugging Face af, en luister dan na die begin van elke klank in die agtergrond teen lae prioriteit. Dit neem tot sowat 1 GB geheue terwyl dit werk of jy soek. Om dit af te skakel vee die model uit en hou wat dit geleer het, vir volgende keer.
settings-clap-ready-empty = Gereed. Klanke word geleer soos pakke bygevoeg word.
settings-clap-ready-all =
    { $count ->
       *[other] Gereed: ken al { $count } klanke
    }
settings-clap-learning = Gereed: leer klanke, { $done } van { $total } tot dusver

## SettingsPage.vue: KI-etikettering

settings-ai-service = Diens
settings-ai-off = Af
settings-ai-off-hint = Pakke word net met die ingeboude reëls geëtiketteer.
settings-ai-local = Plaaslike model
settings-ai-local-hint = Die llm-diens in Hoard se compose-lêer (of cargo xtask llm). Laai hieronder 'n model af; dit loop op hierdie masjien en niks verlaat dit nie.
settings-ai-chatgpt = ChatGPT-plan
settings-ai-chatgpt-hint = Gebruik jou ChatGPT Go-, Plus-, Pro- of Business-plan in plaas van 'n API-sleutel.
settings-ai-openrouter-hint = Een sleutel vir honderde gehuisveste modelle, sommige daarvan gratis. Modelle wat prente aanvaar, is gemerk.
settings-ai-openai-hint = Gehuisves deur OpenAI.
settings-ai-anthropic-hint = Gehuisves deur Anthropic, deur sy OpenAI-versoenbare eindpunt.
settings-ai-gemini-hint = Gehuisves deur Google, deur sy OpenAI-versoenbare eindpunt.
settings-ai-ollama-hint = 'n Ollama-bediener wat jy self laat loop. Verander die adres as dit nie 'n houer met die naam ollama is nie.
settings-ai-custom = Ander (OpenAI-versoenbaar)
settings-ai-custom-hint = Enigiets wat die OpenAI-klets-API praat: LM Studio, vLLM, llama.cpp, LiteLLM, …
settings-ai-connecting = Koppel…
settings-ai-connected =
    { $count ->
        [one] Gekoppel · { $count } model
       *[other] Gekoppel · { $count } modelle
    }
settings-ai-connected-none = Gekoppel, maar dit lys geen modelle nie; tik die model se naam
settings-chatgpt-connected-none = Gekoppel; tik die model se naam
settings-ai-takes-images = aanvaar prente
settings-ai-saved = KI-etikettering: { $service }
settings-ai-saved-off = KI-etikettering is af
settings-ai-reset = KI-etikettering: terug na die verstek
settings-ai-on = Aan: { $service } · { $model }
settings-ai-url = Adres
settings-ai-key = API-sleutel
settings-ai-key-saved = Gestoor (tik om te vervang)
settings-ai-key-paste = Plak jou sleutel
settings-ai-key-optional = Geen (opsioneel)
settings-ai-key-remove = Verwyder
settings-ai-get-key = Kry 'n sleutel
settings-ai-model = Model
settings-ai-model-pick = Kies of tik 'n model
settings-ai-model-name = Modelnaam
settings-ai-refresh = Verfris
settings-ai-connect = Koppel
settings-ai-need-key = Voeg die API-sleutel by om sy modelle te sien
settings-ai-vision = Stuur ook duimnaels (het 'n model nodig wat prente aanvaar)
settings-ai-batch = Per versoek
settings-ai-batch-unit = bates (minder vir klein plaaslike modelle, meer vir groot gehuisveste modelle)

## SettingsPage.vue: ChatGPT-aanmelding

settings-chatgpt-account = Rekening
settings-chatgpt-checking = Gaan na…
settings-chatgpt-status-as = Aangemeld as { $email }
settings-chatgpt-status = Aangemeld
settings-chatgpt-signed-in-as = By ChatGPT aangemeld as { $email }
settings-chatgpt-signed-in = By ChatGPT aangemeld
settings-chatgpt-signed-out = Van ChatGPT afgemeld
settings-chatgpt-continue = Gaan voort met ChatGPT
settings-chatgpt-sign-out = Meld af
settings-chatgpt-sign-out-title = Meld van ChatGPT af?
settings-chatgpt-sign-out-in-use = KI-etikettering gebruik jou ChatGPT-plan, dus stop dit totdat jy weer aanmeld of 'n ander diens kies.
settings-chatgpt-sign-out-body = Hoard vergeet die aanmelding en vra OpenAI om dit te beëindig.
settings-chatgpt-manage = Bestuur gebruik
settings-chatgpt-finish-before = Voltooi die aanmelding in die venster wat oopgegaan het (
settings-chatgpt-finish-link = maak dit weer oop
settings-chatgpt-finish-middle = ). As dit eindig op 'n bladsy wat nie wil laai nie, by 'n adres wat begin met{ " " }
settings-chatgpt-finish-after = , kopieer daardie adres en plak dit hier:
settings-chatgpt-paste = Die adres waarop die aanmelding geëindig het
settings-chatgpt-finish = Voltooi
settings-chatgpt-usage = Etiketteringsversoeke tel teen jou ChatGPT-plan se gebruik. Bestuur gebruik wys wat Hoard gebruik het en laat jou toe om dit te beperk. Om Hoard van ChatGPT self te ontkoppel, gaan na Settings → Security and login → Sign in with ChatGPT op chatgpt.com.

## SettingsPage.vue: Plaaslike modelle

settings-local-downloading-progress = Laai af { $percent }% · { $done } van { $total }
settings-local-downloading = Laai af…
settings-local-incomplete = Aflaai het gestop
settings-local-failed = Kon laas nie begin nie
settings-local-in-use-running = In gebruik · loop
settings-local-in-use = In gebruik
settings-local-starting = Begin…
settings-local-running = Loop
settings-local-ready-images = Gereed · aanvaar prente
settings-local-ready-text = Gereed · net teks
settings-local-delete-title = Vee { $name } uit?
settings-local-delete-in-use = KI-etikettering gebruik hierdie model, dus stop dit totdat jy 'n ander kies. Sy lêers word van die modelbediener uitgevee.
settings-local-delete-downloading = Die aflaai stop en wat tot dusver afgekom het, word uitgevee.
settings-local-delete-body = Sy lêers word van die modelbediener uitgevee. Jy kan dit later weer aflaai.
settings-local-delete = Vee uit
settings-local-deleting = Vee uit…
settings-local-cancel = Kanselleer
settings-local-resume = Hervat
settings-local-download = Laai af
settings-local-start-before = Begin dit met{ " " }
settings-local-start-or = { " " }(of{ " " }
settings-local-start-developing = { " " }wanneer jy ontwikkel), en{ " " }
settings-local-start-retry = probeer weer
settings-local-start-after = . 'n Bediener wat net een model laat loop, werk ook: gee sy model se naam hieronder.
settings-local-list = Op die modelbediener
settings-local-none = Nog niks afgelaai nie. Kies een hieronder; dit word op die bediener gehou, en jy kan enige tyd oorskakel.
settings-local-catalog = Modelle om af te laai
settings-local-size = { $size } GB · { $license }
settings-local-other = Nog 'n model van Hugging Face
settings-local-other-placeholder = Nog een van Hugging Face: owner/name-GGUF:Q4_K_M

## SettingsPage.vue: Pakke byvoeg

settings-store-pages = Winkelbladsye
settings-store-pages-what = Nuwe pakke word in die agtergrond in die winkels opgesoek, sodat hulle hul winkelbladsy, verkoper en lisensie kry.
settings-store-lookup = Soek winkelbladsye outomaties op
settings-unreal = Unreal-pakkette
settings-unreal-reset = Unreal-pakkette: terug na die verstek
settings-unreal-what = Wat om met .uasset-lêers te doen.
settings-keep-unreal-cache = Hou Unreal se kaslêers (.ddp)
settings-conv = Omskakelreëls
settings-conv-what = Skakel lêers wat Hoard hou na een formaat om, soos elke OBJ en FBX na GLB, sodat die biblioteek eenvormig is. Die omgeskakelde lêer neem die oorspronklike se plek in, met sy naam, etikette, versamelings en skakels. Lêers in gemonitorde vouers word nooit verander nie.
# A checkbox that turns one conversion rule on or off.
settings-conv-rule-on = Aan
settings-conv-to = Skakel om na
# Heading over the file formats a rule converts.
settings-conv-from = Van
settings-conv-remove = Verwyder
settings-conv-remove-label = Verwyder reël { $n }
settings-conv-taken = 'n Ander reël skakel hierdie formaat reeds om
settings-conv-upright = Rig modelle regop terwyl hulle omgeskakel word (Y op, wys na +Z), soos die pak se modelle gewys word
settings-conv-flac-what = Die klank bly presies dieselfde, in omtrent die helfte van die spasie, en alles anders in die WAV (lusmerke, aanwysmerkers, etikette) word in die FLAC gehou, sodat die WAV enige tyd presies soos dit was teruggesit kan word. WAV’s met swewendepunt- of 32-bis-monsters bly WAV.
settings-conv-add = Voeg 'n reël by
# Before a number of days: "Keep originals for [30] days".
settings-conv-keep = Hou oorspronklikes vir
settings-conv-keep-days =
    { $count ->
        [one] dag
       *[other] dae
    }
settings-conv-keep-what = Tot dan kan 'n omgeskakelde lêer se bladsy die oorspronklike terugsit. Teksture word nie in 'n omgeskakelde model gekopieer nie: dit verwys na die beeldlêers langsaan. 'n Model se .mtl- of .bin-lêers bly.
settings-conv-save = Stoor reëls
settings-conv-revert = Ontdoen veranderinge
settings-conv-existing = Skakel lêers om wat reeds in die biblioteek is
settings-conv-saved = Omskakelreëls gestoor. Hulle geld vir pakke wat van nou af bygevoeg word.
settings-conv-converting =
    { $count ->
        [one] Skakel een lêer in die agtergrond om
       *[other] Skakel { $count } lêers in die agtergrond om
    }
settings-conv-nothing = Niks in die biblioteek hoef omgeskakel te word nie.
settings-conv-ask-title =
    { $count ->
        [one] Skakel een lêer om wat reeds in die biblioteek is?
       *[other] Skakel { $count } lêers om wat reeds in die biblioteek is?
    }
settings-conv-ask-body =
    { $packs ->
        [one] Dit is in een pak.
       *[other] Hulle is in { $packs } pakke.
    } Elke oorspronklike word { $days } dae gehou, en tot dan kan dit vanaf sy bladsy teruggesit word.
settings-conv-ask-busy =
    { $count ->
        [one] Een is in 'n pak wat nog bygevoeg word; dit word omgeskakel sodra dit klaar is.
       *[other] { $count } is in pakke wat nog bygevoeg word; hulle word omgeskakel sodra dit klaar is.
    }
settings-conv-ask-list = Lêers wat omgeskakel sou word
settings-conv-ask-more = …en nog { $count }
settings-conv-ask-skipped = Gelaat soos hulle is:
settings-conv-skip-watched =
    { $count ->
        [one] een lêer in 'n gemonitorde vouer
       *[other] { $count } lêers in gemonitorde vouers
    }
settings-conv-skip-unity =
    { $count ->
        [one] een lêer wat 'n Unity-projek by sy naam ken
       *[other] { $count } lêers wat 'n Unity-projek by hul name ken
    }
settings-conv-skip-used =
    { $count ->
        [one] een lêer waarna 'n toneel of 'n ander lêer verwys
       *[other] { $count } lêers waarna 'n toneel of 'n ander lêer verwys
    }
settings-conv-skip-beside =
    { $count ->
        [one] een lêer waarvan die omgeskakelde kopie reeds in sy pak is
       *[other] { $count } lêers waarvan die omgeskakelde kopieë reeds in hul pakke is
    }
settings-conv-skip-blender =
    { $count ->
        [one] een lêer wat Blender nog nie gelees het nie (Instellings → Gereedskap)
       *[other] { $count } lêers wat Blender nog nie gelees het nie (Instellings → Gereedskap)
    }
settings-conv-ask-new = Stoor, net nuwe pakke
settings-conv-ask-save-convert =
    { $count ->
        [one] Stoor en skakel dit om
       *[other] Stoor en skakel { $count } lêers om
    }
settings-conv-ask-convert =
    { $count ->
        [one] Skakel dit om
       *[other] Skakel { $count } lêers om
    }
settings-unreal-off = Los soos dit is
settings-unreal-off-hint = Skakel om vanaf 'n pak se bladsy wanneer jy wil.
settings-unreal-keep = Skakel om, hou oorspronklikes
settings-unreal-keep-hint = Teksture, klanke en materiale kom in algemene formate uit; die .uasset bly ook.
settings-unreal-replace = Skakel om, gooi oorspronklikes weg
settings-unreal-replace-hint = Bespaar spasie sodra die inhoud uit is. Mase wag steeds vir die Unreal-werker.

## SettingsPage.vue: Aflaaie

settings-tn = Tekstuurname
settings-tn-saved = Tekstuurname gestoor
settings-tn-reset = Tekstuurname: terug na die verstek
settings-tn-what = 'n Materiaal se kaarte gaan uit benoem na hom en waarvoor elke kaart is, hoe die lêers ook al benoem is: Rock_Normal.png, nie rock_moss_xeokah0_raw_8K_Normal.png nie. Die lêers in die biblioteek word nie aangeraak nie, en 'n kaart wat 'n model of MTL wat daarmee saam gestuur is noem, behou daardie naam, sodat die model dit steeds vind.
settings-tn-toggle = Benoem tekstuurkaarte na hul materiaal
settings-tn-style = Styl
settings-tn-style-group = Benoemingstyl
settings-tn-descriptive = Beskrywend
settings-tn-short = Kort
settings-tn-custom = Jou eie
settings-tn-pattern = Patroon
settings-tn-hint-name = { " " }die materiaal,{ " " }
settings-tn-hint-map = { " " }waarvoor die kaart is,{ " " }
settings-tn-hint-size = { " " }sy grootte wanneer die stel in meer as een kom (aan die einde bygevoeg as die patroon dit weglaat).
settings-tn-example = Voorbeeld
settings-tn-suffixes = Agtervoegsels vir elke soort kaart
settings-tn-slots = In GLB-aflaaie word 'n tekstuur wat sonder 'n eie lêer binne-in 'n model gepak is, benoem na die materiaal en die gleuf wat dit vul, en hierdie gleuwe het ook agtervoegsels:
settings-tn-endings = Jou eie eindes
settings-tn-endings-what = 'n Tekstuur wat nie een van 'n materiaal se kaarte is nie, behou sy eie naam, tensy dit op een van hierdie eindig: _diff → _BC stuur rock_diff.png as rock_BC.png. Laat die tweede leeg om die einde weg te laat.
settings-tn-ending-from = Einde
settings-tn-ending-from-example = _diff
settings-tn-ending-to = Vervang met
settings-tn-ending-to-example = _BC
settings-tn-ending-add = Voeg 'n einde by
settings-tn-ending-remove = Verwyder
settings-tn-ending-remove-label = Verwyder { $ending }

## SettingsPage.vue: Algemeen en Verbinding

settings-name = Naam
settings-name-what = Wat hierdie bediener in die boonste balk, die blaaieroortjie en op die aanmeldbladsy genoem word, sodat jy met meer as een hoard kan sien watter een watter is.
settings-name-what-desktop = Wat hierdie biblioteek in die boonste balk genoem word.
settings-address = Adres
settings-address-what = Die adres wat mense en toepe gebruik om Hoard te bereik, wanneer dit nie die een is waarop hierdie blaaier is nie: dié van 'n omgekeerde instaanbediener, 'n tonnel of 'n tailnet-naam, soos https://hoard.example.com. Skakels wat Hoard uitdeel (aan Claude en ander toepe, by aanmelding, op sy sertifikaat) gebruik dit.
settings-public-url = Publieke adres
settings-public-url-placeholder = Uit die blaaier se adres (bv. https://hoard.example.com)
settings-public-url-default = uit die blaaier se adres

## ProfilerPanel.vue: die profileerder bo-aan Instellings → Werkverrigting

profiler = Profileerder
profiler-what = Wat Hoard die afgelope tien minute gedoen het, elke twee sekondes bygewerk terwyl jy kyk. Dit word net in die geheue gehou en begin oor wanneer Hoard herbegin.
profiler-starting = Die eerste lesings kom binne 'n oomblik.
profiler-failed = Kon nie die profileerder lees nie: { $error }
profiler-cpu = Verwerkergebruik
profiler-cpu-hoard = Hoard
profiler-cpu-machine = Hele masjien
profiler-cpu-summary = Hoard gebruik { $hoard } van die verwerkers, en die hele masjien { $machine }.
profiler-ram = RAM
profiler-ram-peak = Hoogste
profiler-ram-of = { $used } van { $total }
profiler-ram-summary = Hoard gebruik { $hoard } RAM, en het die afgelope tien minute hoogstens { $peak } gebruik.
profiler-serving = Versoeke aan die gang
profiler-working = Besig met
profiler-working-none = Niks het in die agtergrond geloop nie.
profiler-working-more =
    { $count ->
        [one] En nog een.
       *[other] En nog { $count }.
    }
profiler-requests = Tyd aan versoeke bestee
profiler-requests-what = Elke staaf is tien sekondes se versoeke, hul tyd verdeel volgens waarheen dit gegaan het.
profiler-part-db = Databasis
profiler-part-db-title = Wag vir die databasis en voer sy navrae uit
profiler-part-disk = Skyf
profiler-part-disk-title = Lees gestoorde lêers, en pers saam wat gestuur word
profiler-part-send = Stuur
profiler-part-send-title = Wag terwyl die netwerk neem wat gestuur is
profiler-part-other = Ander
profiler-part-other-title = Werk die antwoord uit
profiler-request-count =
    { $count ->
        [one] { $count } versoek
       *[other] { $count } versoeke
    }
profiler-requests-none = Geen versoeke in die afgelope tien minute nie.
profiler-slowest = Stadigste: { $route }, { $time }
profiler-routes = Volgens roete
profiler-route = Roete
profiler-count = Versoeke
profiler-average = Gemiddeld
profiler-p95 = Stadigste 5%
profiler-split = Waarheen die tyd gegaan het
profiler-sent = Gestuur
profiler-portal = die koppelvlak se eie lêers

## SettingsPage.vue: Werkverrigting

settings-render = 3D-duimnaels
settings-render-toggle = Lewer duimnaels vir 3D-modelle
settings-gpu-on = Op die GPU: { $renderer }
settings-gpu-software = Geen GPU gevind nie, dus in sagteware ({ $renderer })
settings-gpu-none = Geen GPU of sagteware-weergewer gevind nie, dus kry modelle geen duimnaels nie
settings-thumbs = Duimnaels
settings-thumbs-what = Gestoor as WebP, saamgepers of presies, wat ook al kleiner is. 'n Klein prent wat soos dit is kleiner is, bly sy eie duimnael. 'n Verandering hier maak die duimnaels wat jy het in die agtergrond oor.
settings-previews-size = Voorskoue: { $size }
settings-thumbs-saved = Duimnaels: { $quality }
settings-thumbs-size = Grootte
settings-thumbs-size-option = { $px } px
settings-thumbs-quality = Kwaliteit { $quality }.
settings-thumbs-small = Kleiner
settings-thumbs-small-hint = Goed in die rooster; effens sag van naby.
settings-thumbs-balanced = Gebalanseer
settings-thumbs-balanced-hint = Moeilik om van die oorspronklike te onderskei op duimnaelgrootte.
settings-thumbs-sharp = Skerper
settings-thumbs-sharp-hint = Omtrent twee keer so groot as Gebalanseer.
settings-motion-thumbs = Bewegende duimnaels vir animasies
settings-motion-thumbs-what = Elke animasie kry ook 'n kort fliek wat herhaal, gewys terwyl jy na sy teël wys. Hulle neem omtrent 40 KB elk en 'n ruk om vir 'n groot biblioteek te maak. As jy dit afskakel, word hulle uitgevee.
settings-motion-fps = Raamtempo
settings-motion-fps-option = { $fps } fps
settings-motion-fps-what = Gladder flieks neem langer om te maak en meer plek: omtrent twee keer soveel teen 24 fps as teen 12, en nog meer teen 30. As jy dit verander, word hulle almal weer gemaak.
settings-limits = Werk en limiete
settings-limits-what = Elkeen stoor wanneer jy die veld verlaat of Enter druk. Groottes neem eenhede: 100 GB, 512 MB, 1,5 TB; 'n gewone getal is GB.
settings-workers = Agtergrondwerkers
settings-workers-unit = take gelyktydig (invoer, etikettering, omskakelings)
settings-unreal-workers = Unreal-omskakelings
settings-unreal-workers-unit = gelyktydig, uit die werkers (elkeen gebruik baie meer geheue en skyfspasie)
settings-workers-free-memory = Meer as een taak
settings-workers-free-memory-off = Begin soveel as hierbo gestel
settings-workers-free-memory-on = Begin nog een net terwyl geheue vry is
settings-workers-free-memory-unit = % van die geheue vry om elke taak ná die eerste te begin
settings-workers-free-memory-what = Laat ruimte vir ander werk op dieselfde rekenaar: met minder geheue vry as dít, wag Hoard dat ’n taak klaarmaak voordat dit nog een begin. Een taak loop altyd.
settings-max-upload = Grootste oplaai
settings-max-upload-unit = per lêer
settings-max-expand = Grootste pak
settings-max-expand-unit = sodra uitgepak
settings-conversion-cache = Omgeskakelde aflaaie
settings-conversion-cache-unit-now = hoogstens gehou, nou { $size }; die minste onlangs gebruikte gaan eerste
settings-conversion-cache-unit = hoogstens gehou; die minste onlangs gebruikte gaan eerste
settings-cache-limit = Kaslimiet
settings-cache-limit-unit = hoogstens, Unreal Editor ingesluit
settings-cache-limit-what = Die kas is alles wat Hoard hou behalwe jou biblioteek en sy databasis: duimnaels en voorskoue, invoere wat uitgepak word, omskakelings se kladruimte, en die programme en modelle wat dit aflaai, Unreal Editor ingesluit. By die limiet wag nuwe werk, en werk wat aan die gang is, stop en gaan terug in die tou. Werk stop ook wanneer 'n skyf waarop Hoard skryf amper vol is.
settings-db-log-limit = Databasislog
settings-db-log-limit-unit = leeggemaak sodra dit so groot is; 0 nooit
settings-db-log-limit-what = Hoard skryf elke verandering eers na ’n log langs die databasis en skuif dit later in. Terwyl take en bladsye aanhou lees, kan die log nie oor begin nie, dus groei dit tot gigagrepe en word elke lees stadiger. Verby hierdie grootte maak Hoard dit leeg en hou skryfwerk hoogstens ’n sekonde terug.
settings-cache-limit-now = { $used } nou gebruik ({ $pct }%): Unreal Editor { $unreal }, werk aan die gang { $work }, voorskoue { $previews }, gereedskap en modelle { $tools }
settings-cache-full = Die kas is by sy limiet, so agtergrondwerk wag. Verhoog die limiet, of maak plek.

## SettingsPage.vue: Instandhouding

settings-updates = Bywerkings
settings-version = Dit is Hoard { $version }.
settings-update-check = Kyk een keer per dag op GitHub vir 'n nuwe weergawe
settings-desktop-updates = Hoard soek elke keer as dit begin na ’n nuwe weergawe, laai dit in die agtergrond af en installeer dit wanneer jy dit toemaak.
settings-backups = Geskeduleerde rugsteun
settings-backups-what = Die databasis maak self rugsteun; elke rugsteun wys in die geskiedenis hieronder.
settings-backup-every = Maak rugsteun
settings-backup-off = Nooit
settings-backup-daily = Elke dag
settings-backup-weekly = Elke week
settings-backup-keep = Hou
settings-backup-keep-unit = nuutste geskeduleerde rugsteune
settings-backup-copy-to = Kopieer ook na
settings-backup-copy-to-none = Geen ander gids nie
settings-backups-kept = Elkeen gaan in die rugsteungids as hoard-auto-…db, en na die ander gids (’n ander skyf, of een wat ’n sinkroniseer-app rugsteun) as daar een is, gegee deur sy volle pad op die bediener. Net ouer geskeduleerde rugsteune word verwyder; dié wat met die hand gemaak is, bly.
about-what = Hoard hou speelbates (modelle, teksture, klanke, musiek, sprites en meer) in een biblioteek wat jy kan deursoek, voorskou en uit neem, gedeel met almal wat jy toelaat.
about-version = Weergawe
about-edition = Uitgawe
about-edition-server = Bediener
about-edition-desktop = Rekenaartoep
about-edition-steam = Rekenaartoep van Steam
about-made-by = Gemaak deur
about-source = Bronkode op GitHub
about-issues = Rapporteer ’n probleem
about-discord = Gesels met ons op Discord
about-steam = Hoard op Steam
about-license = Lisensie
about-license-what = Hoard is oopbron onder die MIT No Attribution-lisensie: gebruik dit, verander dit en deel dit net soos jy wil.
about-downloaded = Afgelaai wanneer nodig
about-downloaded-what = Hoard kom nie met hierdie nie. Dit laai elkeen af die eerste keer dat iets dit nodig het, en elkeen kom onder sy eie lisensie.
about-blender = Skakel 3D-modelle om en maak hul duimnaels.
about-ffmpeg = Skakel klank en video om en maak hul voorskoue.
about-siglip = Vind prente volgens wat daarin is.
about-clap = Vind klanke volgens hoe hulle klink.
about-models = Modelle wat jy vir die plaaslike KI-bediener kies, val onder hul makers se lisensies.
about-built-with = Gebou met
about-built-with-what = Die oopbron-biblioteke waaruit Hoard gemaak is, met hul lisensies.
about-steamworks = Die Steam-weergawe sluit ook die Steamworks SDK in, © Valve Corporation.
about-licenses-loading = Laai die lys…
about-licenses-failed = Die lys kon nie gelaai word nie.
about-filter = Filtreer volgens naam of lisensie
about-count = { $shown } van { $total }
about-no-license = Geen lisensie gegee nie
about-report = Rapporteer ’n probleem…
report-title = Rapporteer ’n probleem
report-what = Dit is wat ’n issue op GitHub nodig het sodat die probleem nagegaan kan word. Niks privaats is daarin nie: toegangstokens, wagwoorde, sleutels, e-posadresse en jou naam in vouerpaaie word uitgehaal. Lees dit deur voor jy dit stuur.
report-loading = Stel die verslag saam…
report-failed = Die verslag kon nie saamgestel word nie: { $error }
report-log = Wat die bediener onlangs gelog het
report-copy = Kopieer
report-copied = Verslag gekopieer.
report-github = Open ’n issue op GitHub
report-github-hint = Die nuwe issue word hiermee ingevul. As die log te lank daarvoor is, gaan net sy laaste reëls in; Kopieer het alles.
report-close = Maak toe

## Batesoorte (api.ts)

api-kind-texture = Teksture
api-kind-vector = Vektorkuns
api-kind-sheet = Sprite-blaaie
api-kind-audio = Klank
api-kind-model = Modelle
api-kind-animation = Animasies
api-kind-font = Lettertipes
api-kind-shader = Shaders
api-kind-material = Materiale
api-kind-video = Video
api-kind-document = Dokumente
api-kind-data = Data
api-kind-other = Ander
api-kind-texture-name = teksture
api-kind-vector-name = vektorkuns
api-kind-sheet-name = sprite-blaaie
api-kind-audio-name = klank
api-kind-model-name = modelle
api-kind-animation-name = animasies
api-kind-font-name = lettertipes
api-kind-shader-name = shaders
api-kind-material-name = materiale
api-kind-video-name = video
api-kind-document-name = dokumente
api-kind-data-name = data
api-kind-other-name = ander

## Kennisgewings, dialoë en laai (ui.ts, UiLayer.vue, lazy.ts)

news-button = { $count } nuut
news-button-title =
    { $count ->
        [one] { $count } nuwe ding in Hoard
       *[other] { $count } nuwe dinge in Hoard
    }
news-pip =
    { $count ->
        [one] Nuut in Hoard
       *[other] { $count } nuwe dinge hier
    }
news-title = Nuut in Hoard
news-to-find =
    { $count ->
        [one] { $count } om te vind
       *[other] { $count } om te vind
    }
news-close = Maak toe
news-got-it = Reg so
news-take-me = Neem my soontoe
news-look-again = Kyk weer
news-none = Niks nuuts om nou te vind nie.
news-seen-lately = Onlangs gesien
news-stop-pointing = Hou op om nuwe dinge uit te wys
news-point-out = Wys weer nuwe dinge uit
news-mark-all = Merk alles as gesien
news-marked-seen =
    { $count ->
        [one] { $count } ding as gesien gemerk
       *[other] { $count } dinge as gesien gemerk
    }
news-explorer-far-title = Die maasverkenner sien verder
news-explorer-far-body = Modelle wys as duimnaels tot 100 m ver. Ware grootte lê die rye so uit dat elke model soveel vloerblokke kry as wat dit nodig het, en sleep om rond te kyk hou die muis vas, soos in ’n speletjie.
news-experiments-title = Probeer funksies vroeg
news-experiments-body = Instellings › Eksperimenteel lys funksies waaraan nog gewerk word, elkeen af totdat jy dit in jou blaaier aanskakel. Eerste: ver kopieë in die maasverkenner.
news-pack-covers-title = Pakke wys hul eie prente
news-pack-covers-body = ’n Pak wat met voorskoue of skermkiekies kom, gebruik hulle as sy omslag en blaai daardeur terwyl die wyser op die pakkelys daaroor is, en op sy paneel.
news-models-read-title = Meer 3D-formate, sonder Blender
news-models-read-body = Collada-, X3D-, VRML-, OFF- en VRM-modelle, BVH-animasies en Gaussiese splats kry nou duimnaels, feite en die 3D-kyker sonder Blender, en kan as GLB afgelaai word.
news-mesh-explorer-title = Vlieg tussen ’n soektog se modelle
news-mesh-explorer-body = Die kubusknoppie bo soekresultate met 3D-modelle maak die maasverkenner oop: elke model wat die soektog gevind het, in rye op ’n eindelose vloer om tussen rond te vlieg.
news-tag-lookalikes-title = Voeg etikette saam wat eenders lyk
news-tag-lookalikes-body = Etikette wat na dieselfde een lyk, soos ’n meervoud, woorde wat aanmekaar geskryf is, ’n letter wat ontbreek of ’n kaal woord en sy tweeling met ’n naamruimte, word gelys om saam te voeg of as verskillend te merk.
news-mcp-everything-title = KI-toepe kan doen wat jy kan
news-mcp-everything-body = Claude en ander KI-toepe wat oor MCP gekoppel is, kan nou alles doen wat die Hoard-webtoep doen, met presies die toestemmings van die rekening of teken waarmee hulle aanmeld.
news-themes-title = Tien ligte en tien donker temas
news-themes-body = Lug, Kruisement, Appelkoos en Suurlemoen sluit by die ligte temas aan en Middernag, Strandmeer en Neon by die donkeres, en die nuwe voorkoms versprei vanaf die teël wat jy kies.
news-tiles-move-title = Hou teëls aan die beweeg
news-tiles-move-body = Animasies en geanimeerde prente op die biblioteekteëls kan heeltyd speel, nie net onder die wyser nie.
news-motion-trails-title = Bewegingspore op animasies
news-motion-trails-body = ’n Animasie se duimnael trek die pad na wat sy karakter volg, met ’n kolletjie waar dit nou is.
news-tags-under-title = ’n Etiket vind alles daaronder
news-tags-under-body = As jy ’n etiket in die soekblokkie tik, vind dit ook alles daaronder, ’n minus voor laat dit alles uit, en ’n bate se paneel wys die breër etikette waaronder sy eie val.
news-motion-fps-title = ’n Raamtempo vir bewegende duimnaels
news-motion-fps-body = Animasieduimnaels kan nou teen 12, 24 of 30 rame per sekonde gemaak word.
news-text-size-title = Teksgrootte en spasiëring
news-text-size-body = Maak die skrif groter of kleiner en die bladsy ruimer of kompakter, en kies wat die teëls en die boonste balk wys.
news-tag-tree-title = Etikette binne etikette
news-tag-tree-body = Plaas ’n etiket onder ’n breër een, sodat ’n soektog na voertuig ook motor en sedan vind. Plaas hulle in mekaar op Instellings → Etikette of op ’n etiket se eie bladsy.
news-bulk-edit-title = Wysig baie tegelyk
news-bulk-edit-body = Kies ’n paar bates en druk E om hul etikette, lisensie, gradering en meer saam te verander, met Ontdoen.
news-backups-title = Geskeduleerde rugsteun
news-backups-body = Rugsteun die databasis elke dag of elke week, hou die nuutste paar en kopieer elkeen na ’n ander vouer.
ui-undo = Ontdoen
ui-today = vandag
ui-yesterday = gister
ui-days-ago =
    { $days ->
        [one] { $days } dag gelede
       *[other] { $days } dae gelede
    }
ui-notifications = Kennisgewings
ui-dismiss = Wys weg
ui-cancel = Kanselleer
ui-lazy-loading = Laai { $what }…
ui-lazy-failed = Kon nie { $what } laai nie.
ui-lazy-reload = Herlaai die bladsy

## ResetButton.vue

reset-title = Terugstel na die verstek: { $value }
reset-label = Terugstel na die verstek, { $value }

## SizeInput.vue

size-invalid = 'n Grootte soos 100 GB, 512 MB of 1,5 TB
size-hint = 'n Grootte soos 100 GB, 512 MB of 1,5 TB; 'n gewone getal is GB

## AuthPanel.vue (Instellings → Verifikasie)

auth-load-failed = Kon nie die verifikasie-instellings laai nie: { $error }
auth-saved = Gestoor. Dit geld vir die volgende aanmelding.
auth-method-internal = Intern
auth-method-internal-hint = Name en wagwoorde wat Hoard hou, bygevoeg in Instellings → Rekening.
auth-method-ldap-hint = 'n Gids gaan die naam en wagwoord na wat op die aanmeldbladsy getik is: OpenLDAP, FreeIPA, LLDAP, of 'n ander LDAP-bediener.
auth-method-ad-hint = Windows-domeinrekeninge meld aan met hul gewone naam en wagwoord.
auth-method-oauth-hint = 'n “Meld aan met…”-knoppie wat na Google, Microsoft, GitHub, Keycloak, Authentik of 'n ander verskaffer gaan en terug.
auth-session-unused = Ná 30 dae ongebruik
auth-session-1h = 1 uur ná aanmelding
auth-session-8h = 8 uur ná aanmelding
auth-session-day = 'n Dag ná aanmelding
auth-session-week = 'n Week ná aanmelding
auth-session-30d = 30 dae ná aanmelding
auth-session-hours =
    { $hours ->
        [one] { $hours } uur ná aanmelding
       *[other] { $hours } uur ná aanmelding
    }
auth-role-view = Kan kyk
auth-role-edit = Kan verander
auth-role-admin = Admin
auth-role-word-view = kan kyk
auth-role-word-edit = kan verander
auth-role-word-admin = admin
auth-role-word-default = { $role } (die verstekrol)
auth-tls-starttls-hint = Gewone LDAP (poort 389) wat na TLS oorskakel voordat enigiets gestuur word.
auth-tls-ldaps-hint = TLS van die begin af (poort 636).
auth-tls-none = Geen
auth-tls-none-hint = Wagwoorde gaan oor die netwerk soos hulle is. Net op 'n netwerk wat jy vertrou.
auth-test-failed = Kon nie toets nie: { $error }
auth-preset-custom = Ander (OpenID Connect)
auth-preset-custom-note = Keycloak, Authentik, Authelia, Okta, Zitadel en ander: gee die issuer en Ontdek vul die adresse in.
auth-preset-google-note = Maak 'n OAuth-kliënt (Web application) in Google Cloud Console → APIs & Services → Credentials. Google stuur geen groepe nie, so gee rolle in Instellings → Rekening, en skakel die maak van rekeninge by die eerste aanmelding af tensy enigiemand met 'n Google-rekening moet kan inkom.
auth-preset-microsoft-note = Registreer 'n toep in Entra ID → App registrations ('n Web-herleiding na die adres hieronder). Sit jou tenant-ID in die plek van “organizations” om net jou organisasie in te laat. Vir rolle uit groepe, voeg die groups-claim by onder Token configuration: dit lys groep-ID's.
auth-preset-github-note = Maak 'n OAuth-toep in GitHub → Settings → Developer settings. GitHub stuur geen groepe nie, so gee rolle in Instellings → Rekening, en skakel die maak van rekeninge by die eerste aanmelding af tensy enigiemand met 'n GitHub-rekening moet kan inkom.
auth-preset-gitlab-note = Maak 'n toepassing in GitLab → Preferences → Applications (of jou instansie se admin-area: verander gitlab.com in die adresse).
auth-discovered = Die verskaffer se adresse is ingevul.
auth-copied = Gekopieer
auth-copy-failed = Kon nie kopieer nie: kies dit en kopieer dit self
auth-sign-in-with = Meld aan met
auth-own-accounts-still-work = Hoard se eie rekeninge meld steeds met hul eie wagwoorde aan, so 'n gids of verskaffer wat af is of verkeerd opgestel is, kan jou nie uitsluit nie.
auth-sessions = Sessies
auth-sign-out-after = Meld mense af
auth-ldap-server = LDAP-bediener
auth-server-type = Bedienertipe
auth-server-type-custom = Pasgemaak
auth-servers = Bedieners
auth-server-n = Bediener { $n }
auth-remove-server-n = Verwyder bediener { $n }
auth-remove = Verwyder
auth-add-server = Voeg 'n bediener by
auth-servers-hint = Die volgende een word probeer wanneer een nie bereik kan word nie.
auth-security = Sekuriteit
auth-connection-security = Verbindingsekuriteit
auth-skip-verify = Moenie die bediener se sertifikaat nagaan nie (net om dinge uit te probeer)
auth-ca = Sertifikaatowerheid
auth-ca-placeholder = -----BEGIN CERTIFICATE-----  (leeg: dié wat die stelsel vertrou)
auth-lookup = Mense opsoek
auth-anonymously = Anoniem
auth-reader-account = Leesrekening
auth-reader-password = Sy wagwoord
auth-saved-type-to-replace = Gestoor: tik om te vervang
auth-people-under = Mense is onder
auth-name-attribute = Naamattribuut
auth-only-matching = Net inskrywings wat pas by
auth-groups-under = Groepe is onder
auth-groups-under-placeholder = ou=groups,dc=example,dc=com  (leeg: net memberOf)
auth-their-groups = Hul groepe
auth-group-filter-hint = { "{" }dn{ "}" } is die persoon se inskrywing, { "{" }user{ "}" } die naam waarmee hulle aangemeld het.
auth-test = Toets
auth-test-hint = Bereik elke bediener en meld aan as die leesrekening. Met 'n naam en wagwoord meld dit ook as hulle aan en wys wat Hoard daarvan sou maak. Niks word gestoor nie.
auth-test-user = Iemand om as aan te meld
auth-test-user-placeholder = Iemand om as aan te meld (opsioneel)
auth-test-password = Hul wagwoord
auth-testing = Toets…
auth-test-connectivity = Toets verbinding
auth-test-server-ok = bereik, en die leesrekening het aangemeld
auth-test-signed-in-before = { "" }
auth-test-signed-in-middle = { " " }het aangemeld (
auth-test-signed-in-after = ).
auth-test-role = Hul rol sou wees: { $role }.
auth-test-no-role = Hulle is in geeneen van die groepe wat onder Rolle gelys is nie, dus sou hulle weggewys word.
auth-test-groups = Groepe: { $groups }
auth-test-no-groups = Geen groepe gevind nie.
auth-provider = Verskaffer
auth-redirect = Herleidingsadres
auth-copy = Kopieer
auth-redirect-hint = Gee dit aan die verskaffer wanneer jy Hoard se kliënt maak. Dit kom van die publieke adres in Instellings → Verbinding, of die adres wat jy gebruik.
auth-issuer = Issuer
auth-discover = Ontdek
auth-client-id = Kliënt-ID
auth-client-secret = Kliëntgeheim
auth-authorization-url = Magtigingsadres
auth-token-url = Token-adres
auth-userinfo-url = Gebruikersinligting-adres
auth-userinfo-placeholder = (leeg: die ID-token sê wie dit is)
auth-scopes = Scopes
auth-name-from = Naam uit
auth-groups-from = Groepe uit
auth-groups-from-placeholder = (geen)
auth-button = Knoppie
auth-button-placeholder = jou rekening
auth-accounts = Rekeninge
auth-provision = Maak 'n Hoard-rekening die eerste keer dat iemand aanmeld
auth-provision-on-hint = Andersins voeg 'n admin eers elke persoon by, in Instellings → Rekening.
auth-provision-off-hint = 'n Admin voeg eers elke persoon by, in Instellings → Rekening, en kies hoe hulle aanmeld.
auth-open-to-anyone = Enigiemand met 'n { $provider }-rekening kan inkom. Voeg hieronder kykersgroepe by, of skakel dit af en voeg self mense by.
auth-new-accounts = Nuwe rekeninge
auth-roles-from-groups = Rolle uit groepe
auth-roles-hint = Groepe waarvan die lede elke rol kry, een per reël, volgens naam of DN. Die hoogste wat pas, wen, en dit word by elke aanmelding nagegaan. As geen gelys is nie, kry nuwe rekeninge die rol hierbo en 'n admin verander dit daarna. As groepe onder Kan kyk gelys is, mag net lede van 'n gelyste groep aanmeld.
auth-roles-hint-oauth = Groepe waarvan die lede elke rol kry, een per reël, volgens naam of DN (of wat ook al die groups-claim lys). Die hoogste wat pas, wen, en dit word by elke aanmelding nagegaan. As geen gelys is nie, kry nuwe rekeninge die rol hierbo en 'n admin verander dit daarna. As groepe onder Kan kyk gelys is, mag net lede van 'n gelyste groep aanmeld.
auth-saving = Stoor…
auth-save = Stoor

## HttpsPanel.vue (Instellings → Verbinding)

https-load-failed = Kon nie HTTPS laai nie: { $error }
https-off-redirecting = HTTPS is af. Neem jou na http://
https-now-on = HTTPS is aan
https-saved = Gestoor. Nuwe verbindings gebruik die nuwe sertifikaat.
https-now-off = HTTPS is af
https-http3-failed-toast = HTTP/3 kon nie begin nie: { $error }
https-copied = Gekopieer
https-copy-failed = Kon nie kopieer nie: kies dit en kopieer dit self
https-mode-off = Af
https-mode-off-hint = Hoard bedien HTTP. ’n Instaanbediener of tonnel kan HTTPS verskaf.
https-mode-own = Hoard se eie sertifikaat
https-mode-own-hint = Hoard maak een vir hierdie bediener se adresse. Installeer Hoard se sertifikaatowerheid een keer op elke toestel en sy blaaiers vertrou dit.
https-mode-custom = My sertifikaat
https-mode-custom-hint = Een wat jy reeds het, bv. van tailscale cert of Let’s Encrypt. Blaaiers vertrou dit sonder om enigiets te installeer.
https-untrusted-own = Hierdie blaaier vertrou dit nog nie vir { $host } nie: installeer Hoard se sertifikaatowerheid hieronder. Jy sal 'n waarskuwing sien waarby jy kan verbyklik.
https-untrusted-uncovered = Hierdie blaaier vertrou dit nog nie vir { $host } nie: die sertifikaat dek nie hierdie adres nie. Jy sal 'n waarskuwing sien waarby jy kan verbyklik.
https-untrusted = Hierdie blaaier vertrou dit nog nie vir { $host } nie. Jy sal 'n waarskuwing sien waarby jy kan verbyklik.
https-now = Nou
https-start-failed = HTTPS is opgestel maar kon nie begin nie: { $error }
https-on-port = HTTPS is aan, op poort { $port } soos http://.
https-using-it = Hierdie blaaier is via HTTPS verbind.
https-open = Maak { $url } oop
https-trusted = Hierdie blaaier vertrou dit.
https-cert-for-before = Sertifikaat vir{ " " }
https-cert-for-after = , tot { $date }.
https-cert-for-after-own = , tot { $date } (word self hernu).
https-not-covered-before = Dit dek nie{ " " }
https-not-covered-after = { " " }nie, die adres wat jy gebruik.
https-is-off = Hoard se eie HTTPS is af.
https-addresses = Adresse
https-addresses-hint = Die sertifikaat dek die adresse wat Hoard gevind het, en enige wat jy byvoeg ('n naam wat jou roeteerder dit gee, 'n Tailscale-naam).
https-remove-name = Verwyder { $name }
https-another-address = Nog 'n adres
https-another-address-placeholder = Nog 'n adres, bv. nas.local
https-add = Voeg by
https-your-cert = Jou sertifikaat
https-saved-cert-before = Gestoor:{ " " }
https-saved-cert-after = { " " }van { $issuer }, tot { $date }. Plak 'n nuwe een om dit te vervang.
https-pem-before = Die sertifikaat (met sy ketting) en sy privaat sleutel, as PEM-teks: die lêers wat begin met{ " " }
https-pem-after = .
https-certificate = Sertifikaat
https-choose-file = Kies lêer…
https-private-key = Privaat sleutel
https-checked-before = Vir{ " " }
https-checked-after = , van { $issuer }, tot { $date }.
https-checked-after-days =
    , van { $issuer }, tot { $date } ({ $days ->
        [one] { $days } dag
       *[other] { $days } dae
    }).
https-self-signed = Dit is selfondertekend: blaaiers sal daaroor waarsku.
https-key-matches = Die sleutel pas.
https-where-to-get = Waar om een te kry
https-get-tailscale-before = skakel HTTPS vir jou tailnet aan, en voer dan{ " " }
https-get-tailscale-after = { " " }op die bediener uit en laai die twee lêers op. Hulle hou 90 dae: voer dit weer uit en laai hulle weer op voor dan.
https-get-acme-title = Let’s Encrypt of 'n ander ACME-kliënt
https-get-acme-before = (certbot, acme.sh, lego) vir 'n domein wat jy besit: laai{ " " }
https-get-acme-and = { " " }en{ " " }
https-get-acme-after = { " " }op.
https-get-proxy-title = 'n Omgekeerde instaanbediener
https-get-proxy = (Caddy, Traefik, nginx, Cloudflare Tunnel) wat die sertifikaat het: laat HTTPS hier af en laat die instaanbediener gewone http:// na Hoard stuur.
https-trying = Probeer dit…
https-apply = Pas toe
https-apply-hint = Hoard probeer eers die nuwe opstelling, en hou wat dit het as dit nie werk nie.
https-trust-title = Vertrou Hoard op jou toestelle
https-download-ca = Laai hoard-ca.crt af
https-trust-hint = Installeer Hoard se sertifikaatowerheid een keer op elke toestel, en sy blaaiers vertrou hierdie bediener (en enige sertifikaat wat Hoard later daarvoor maak). Dit kan net vir hierdie Hoard instaan. Vingerafdruk (SHA-256):
https-ca-windows = Maak die lêer oop → Install Certificate → Current User → Place all certificates in the following store → Browse → Trusted Root Certification Authorities → Finish. Herbegin die blaaier.
https-ca-macos = Maak die lêer oop; dit gaan na Keychain Access. Dubbelklik daar op “{ $subject }” → Trust → When using this certificate: Always Trust.
https-ca-ios-title = iPhone en iPad
https-ca-ios = Laai dit in Safari af en laat dit toe. Settings → Profile Downloaded → Install. Dan Settings → General → About → Certificate Trust Settings → skakel “{ $subject }” aan.
https-ca-android = Settings → Security → More security settings → Encryption & credentials → Install a certificate → CA certificate, en kies die lêer. (Die name verskil effens tussen fone; soek in Settings na “certificate”.)
https-ca-linux-1 = Debian en Ubuntu:{ " " }
https-ca-linux-2 = . Fedora en Arch:{ " " }
https-ca-linux-3 = . Chrome op Linux hou sy eie lys: Settings → Privacy and security → Security → Manage certificates → Import.
https-ca-firefox = Firefox hou sy eie lys: Settings → Privacy & Security → Certificates → View Certificates → Authorities → Import, en merk “Trust this CA to identify websites”.
https-ca-cli-title = Die hoard-opdragreëlhulpmiddel
https-ca-cli-before = { "" }
https-ca-cli-middle = , of sit die pad in{ " " }
https-ca-cli-after = .
https-options = Opsies
https-redirect = Stuur blaaiers op ander toestelle van http:// na https://
https-redirect-hint = Net bladsylaaie word aangestuur. Die hoard-opdragreëlhulpmiddel, die Unreal-werker, skrips en KI-toepe werk steeds op http://, en so ook http://localhost op die bediener self.
https-http3-hint-before = Vinniger op onbetroubare Wi-Fi en fone. Het HTTPS nodig, en UDP-poort { $port } oop sowel as TCP (in Docker:{ " " }
https-http3-hint-after = ).
https-http3-running = Loop.
https-http3-waits = Dit begin wanneer HTTPS aan is.
https-http3-failed = HTTP/3 kon nie begin nie: { $error }
https-lockout-title = As jy uitgesluit word
https-lockout-1 = { "" }
https-lockout-2 = { " " }op die bediener self werk altyd oor gewone http://. Of skakel HTTPS af vanaf die bediener se opdragreël en begin Hoard weer:{ " " }
https-lockout-3 = { " " }(in Docker:{ " " }
https-lockout-4 = , dan{ " " }
https-lockout-5 = ).

## AccountPanel.vue (Instellings → Rekening)

account-role-view = Kan kyk
account-role-view-hint = Soek, voorskou en aflaai
account-role-edit = Kan verander
account-role-edit-hint = Ook byvoeg, verander, etiketteer, versamel en argiveer
account-role-admin = Admin
account-role-admin-hint = Ook Instellings, rekeninge en instandhouding, en uitvee vir altyd
account-source-internal = 'n Hoard-wagwoord
account-source-ldap = Hul { $directory }-wagwoord
account-source-oauth = Meld aan met { $provider }
account-source-word-directory = gids
account-load-failed = Kon nie rekeninge laai nie: { $error }
account-failed = { $what }: { $error }
account-password-failed = Kon nie jou wagwoord verander nie
account-password-changed = Wagwoord verander. Jou ander toestelle is afgemeld.
account-add-failed = Kon nie { $name } byvoeg nie
account-added = { $name } kan nou aanmeld.
account-role-failed = Kon nie verander wat { $name } kan doen nie
account-remove-title = Verwyder { $name }?
account-remove-body = Hulle word oral afgemeld en kan nie weer aanmeld nie. Niks wat hulle by die biblioteek gevoeg het, word verwyder nie.
account-remove = Verwyder
account-remove-failed = Kon nie { $name } verwyder nie
account-token-failed = Kon nie die token maak nie
account-copied = Gekopieer
account-copy-token-failed = Kon nie kopieer nie: kies die token en kopieer dit self
account-copy-failed = Kon nie kopieer nie: kies dit en kopieer dit self
account-revoke-title = Herroep “{ $name }”?
account-revoke-body = Enigiets wat dit nog gebruik, word van nou af weggewys.
account-revoke = Herroep
account-revoke-failed = Kon nie “{ $name }” herroep nie
account-disconnect-title = Ontkoppel { $app }?
account-disconnect-body = Dit word van nou af weggewys, en moet weer gekoppel word om Hoard te gebruik.
account-disconnect = Ontkoppel
account-disconnect-failed = Kon nie { $app } ontkoppel nie
account-guest-failed = Kon nie dit verander nie
account-never = nooit
account-you = Jy
account-sign-out = Meld af
account-signed-in-as-before = Aangemeld as{ " " }
account-signed-in-as-admin = , wat 'n admin is.
account-signed-in-as-edit = , wat die biblioteek kan verander.
account-signed-in-as-view = , wat kan kyk maar niks kan verander nie.
account-app-signin = Die Hoard-app meld jou self aan, so daar is geen wagwoord nie. Maak hieronder ’n toegangsbewys vir die enjin-inproppe en die hoard-opdrag.
account-password-at-provider = Jou wagwoord word gehou deur die verskaffer waarmee jy aanmeld, so jy verander dit daar.
account-password-at-directory = Jou wagwoord word gehou deur die gids waarmee jy aanmeld, so jy verander dit daar.
account-current-password = Huidige wagwoord
account-new-password = Nuwe wagwoord
account-new-password-again = Nuwe wagwoord weer
account-change-password = Verander wagwoord
account-password-mismatch = Die nuwe wagwoorde stem nie ooreen nie.
account-password-rule = Minstens 8 karakters.
account-people = Mense
account-people-hint = Elke persoon kan kyk (soek, voorskou en aflaai), ook die biblioteek verander (byvoeg, wysig, etiketteer, versamel en argiveer), of boonop 'n admin wees (Instellings, rekeninge en instandhouding, en uitvee vir altyd).
account-you-tag = (jy)
account-signs-in-oauth = Meld aan met die OAuth-verskaffer
account-signs-in-directory = Meld aan met die gids
account-since = sedert { $date }
account-what-can-do = Wat { $name } kan doen
account-name = Naam
account-how-sign-in = Hoe hulle aanmeld
account-password-label = Wagwoord (minstens 8 karakters)
account-password-placeholder = Wagwoord (8+ karakters)
account-what-they-can-do = Wat hulle kan doen
account-add = Voeg by
account-ai-apps = Claude en ander KI-toepe
account-ai-apps-hint = Voeg hierdie adres by Claude of enige MCP-toep. Die eerste keer laat jy dit hier in die blaaier toe; daarna kan dit bates soos jy soek, haal, beskryf en etiketteer.
account-claude-setup = Hoe om dit by Claude te voeg
account-mcp-address = Hoard se MCP-adres
account-copy = Kopieer
account-claude-code-1 = voer uit:{ " " }
account-claude-code-2 = , dan{ " " }
account-claude-code-3 = { " " }om aan te meld.{ " " }
account-claude-code-4 = { " " }beskryf 'n pak.
account-claude-ai = Settings → Connectors → Add custom connector, plak die adres, dan Connect. Dié koppel vanaf Anthropic se bedieners, so Hoard moet oor HTTPS vanaf die internet bereikbaar wees.
account-claude-ai-local = Settings → Connectors → Add custom connector, plak die adres, dan Connect. Dié koppel vanaf Anthropic se bedieners, so Hoard moet oor HTTPS vanaf die internet bereikbaar wees (hierdie adres is nie: stel die publieke adres in Instellings → Verbinding).
account-connection-meta = vir { $user } sedert { $since } · laas gebruik { $used }
account-no-apps = Nog geen toepe gekoppel nie.
account-live = Gebruik Hoard nou
account-live-hint = Apps wat Hoard die afgelope 10 minute iets gevra het. Dit hou homself op datum.
account-live-last = laaste: { $what } · { $when } · versoeke: { $calls }
account-tokens = Toegangtokens
account-tokens-intro = Vir wat nie deur die blaaier kan aanmeld nie: skripte, die opdragreël, MCP-kliënte en die Unreal-werker. Elkeen kan doen wat jy kies, tot wat jy kan, maar nooit rekeninge of tokens bestuur nie.
account-lasting = Langdurige token
account-lasting-intro = Vir die opdragreël, skripte en die Unreal-werker. Word een keer gewys en werk dan totdat jy dit herroep.
account-bearer = MCP-kliënte en ander programme stuur dit in ’n kopreël:
account-tokens-admin = Jy sien almal se tokens en gekoppelde toepe; ander sien hul eie.
account-made-before = { "" }
account-made-after = : kopieer dit nou. Dit word nie weer gewys nie.
account-new-token = Die nuwe token
account-cli-1 = Vir die CLI:{ " " }
account-cli-2 = , of sit dit in{ " " }
account-cli-3 = .
account-done = Klaar
account-token-meta = gemaak { $made } · laas gebruik { $used }
account-token-meta-by = gemaak { $made } deur { $by } · laas gebruik { $used }
account-no-tokens = Nog geen tokens nie.
account-token-name = Wat dit sal gebruik
account-token-name-placeholder = Wat dit sal gebruik, bv. “Unreal-werker”
account-token-role = Wat dit kan doen
account-make-token = Maak 'n token
account-guests = Gaste
account-guests-allow = Laat enigiemand wat die bediener kan bereik, blaai sonder om aan te meld
account-guests-hint = Hulle kan soek, voorskou en aflaai, maar niks byvoeg, verander of uitvee nie, of Instellings sien nie.

## SignIn.vue

signin-create-title = Skep jou rekening
signin-title = Meld aan
signin-setup-lede = Hierdie bediener het nog geen rekening nie. Die een wat jy hier maak, kan alles doen; voeg later rekeninge vir ander mense by vanaf Instellings → Rekening.
signin-overlay-lede = Blaai is hier vir almal oop, maar veranderinge het 'n rekening nodig.
signin-with = Meld aan met { $provider }
signin-or-password = of met 'n naam en wagwoord
signin-username = Gebruikersnaam
signin-name = Naam
signin-new-password = Nuwe wagwoord
signin-password = Wagwoord
signin-password-rule = Minstens 8 karakters.
signin-confirm-password = Bevestig wagwoord
signin-mismatch = Die twee wagwoorde stem nie ooreen nie.
signin-setup-code = Opstelkode
signin-setup-code-hint-before = Die kode wat hierdie bediener gegee is in{ " " }
signin-setup-code-hint-after = .
signin-creating = Skep…
signin-signing-in = Meld aan…
signin-create = Skep rekening
signin-submit = Meld aan
signin-keep-browsing = Hou aan blaai
signin-directory-hint = Gebruik jou { $directory }-naam en -wagwoord.
signin-forgot-1 = 'n Hoard-wagwoord vergeet? Voer op die bediener{ " " }
signin-forgot-2 = { " " }uit (in Docker,{ " " }
signin-forgot-3 = ) vir 'n nuwe een.

## SetupWizard.vue (eerste besoek aan 'n nuwe bediener)

setup-title = Waar moet jou biblioteek woon?
setup-lede = Kies 'n vouer op die bediener waarin Hoard jou pakke hou, of wys dit na 'n vouer met pakke wat jy reeds het. Jy kan later meer liggings, op ander skywe, vanaf Instellings byvoeg.
setup-lede-desktop = Kies 'n vouer waarin Hoard jou pakke hou, of wys dit na 'n vouer met pakke wat jy reeds het. Jy kan later meer liggings, op ander skywe, vanaf Instellings byvoeg.
setup-unreachable = Kon nie die bediener bereik nie: { $error }
setup-unreachable-desktop = Hoard antwoord nie: { $error }
setup-try-again = Probeer weer
setup-loading = Laai…
setup-start = Begin die biblioteek
setup-ready = Jou biblioteek is gereed
setup-managed-before = Nuwe pakke gaan in{ " " }
setup-managed-after = . Los lêers, vouers of argiewe enige plek op die bladsy om jou eerstes by te voeg.
setup-watched-before = Hoard monitor{ " " }
setup-watched-after = ; pakke verskyn soos dit hulle vind. Om ook op te laai, voeg 'n biblioteek wat Hoard hou by vanaf Instellings → Biblioteekliggings.
setup-open = Maak die biblioteek oop

## ConnectApp.vue ('n toep soos Claude vra om aan te meld)

connect-title = Koppel { $app }?
connect-lede-1 = { " " }sal alles in hierdie Hoard kan deursoek, aflaai, beskryf en etiketteer, as{ " " }
connect-lede-2 = . Dit kan nie rekeninge of toegangtokens bestuur nie.
connect-back-before = Jy gaan terug na{ " " }
connect-back-after = . Ontkoppel dit enige tyd in Instellings → Rekening.
connect-allow = Laat toe
connect-cancel = Kanselleer
connect-failed = Kan nie hierdie toep koppel nie
connect-go-library = Gaan na die biblioteek
connect-checking = Gaan na…

## InsecureNotice.vue (die reël wat oor gewone http:// gewys word)

insecure-text = Dit is gewone http://, so 'n paar dinge het HTTPS nodig: 3D met WebGPU, die moderne knipbord, Hoard as 'n toep installeer, en Claude-connectors.
insecure-switch = Skakel oor na https://
insecure-set-up = Stel HTTPS op
insecure-dismiss = Moenie dit weer wys nie

## FormatWizard.vue (Instellings → Winkellêers → Hoard 'n winkel se lêer leer)

formatwizard-too-big = Hierdie lêer is te groot om as 'n winkel s'n gelees te word.
formatwizard-not-json = Hierdie lêer is nie geldige JSON nie, so dit word as teks gewys.
formatwizard-read-failed = Kon nie die lêer lees nie: { $error }
formatwizard-back-title = Terug na die vorm?
formatwizard-back-body = Veranderinge in die TOML gaan verlore: die vorm skryf die formaat weer uit wat dit het.
formatwizard-back-to-form = Terug na die vorm
formatwizard-miss-name = Sy lêers neem nie die naam { $file } nie. Voeg dit by Lêers.
formatwizard-miss-not-the-stores = Dit waaraan dit die winkel se lêers herken, is nie in hierdie lêer nie. Verander Herken aan.
formatwizard-miss-no-title = Dit vind geen titel in hierdie lêer nie. Kies die titel.
formatwizard-miss-short-name = nie sy naam nie
formatwizard-miss-short-not-the-stores = nie die winkel s'n nie
formatwizard-miss-short-no-title = geen titel
formatwizard-saved-packs =
    { $file } gestoor. { $packs ->
        [one] { $packs } pak word
       *[other] { $packs } pakke word
    } weer gelees.
formatwizard-saved = { $file } gestoor.
formatwizard-save-failed = Kon nie die formaat stoor nie: { $error }
formatwizard-zip-failed = Kon nie die zip maak nie: { $error }
formatwizard-stop-title = Hou op om hierdie lêer te leer?
formatwizard-stop-body = Die formaat is nie gestoor nie.
formatwizard-stop = Hou op
formatwizard-label = Formaatassistent
formatwizard-changing = Verander { $name }
formatwizard-starting-from = Begin vanaf { $name }
formatwizard-title = Leer Hoard 'n winkel se lêer
formatwizard-place-1 = { "" }
formatwizard-place-2 = { " " }in{ " " }
formatwizard-place-3 = { "" }
formatwizard-edit-toml = Wysig as TOML
formatwizard-file-reference = Die lêer, ter verwysing.
formatwizard-click-json = Klik op die { $field } in die lêer.
formatwizard-click-text = Klik op die { $field } in die lêer, of kies dit.
formatwizard-pick-first = Kies 'n veld regs, en klik dan hier op sy waarde.
formatwizard-loading = Laai…
formatwizard-the-format = Die formaat
formatwizard-syntax-before = Die sintaksis is in{ " " }
formatwizard-syntax-after = .
formatwizard-store = Winkel
formatwizard-store-placeholder = Die winkel se naam, soos Kenney
formatwizard-files = Lêers
formatwizard-recognize = Herken aan
formatwizard-recognize-json = 'n Sleutel wat net die winkel se lêers het
formatwizard-recognize-text = 'n Reël wat net die winkel se lêers het
formatwizard-recognize-hint = Een manier per reël; enigeen daarvan is genoeg. Nodig wanneer ander lêers dieselfde naam het.
formatwizard-seller = Verkoper
formatwizard-seller-placeholder = Wanneer die lêer dit nie sê nie
formatwizard-tags = Etikette
formatwizard-tags-placeholder = Vir alles wat dit beskryf, geskei deur kommas
formatwizard-fields = Velde
formatwizard-selector = Kieser vir { $field }
formatwizard-clear = Maak { $field } skoon
formatwizard-pick = Kies
formatwizard-what-it-reads = Wat dit lees
formatwizard-read-title = Titel
formatwizard-read-seller = Verkoper
formatwizard-read-license = Lisensie
formatwizard-read-url = Winkelbladsy
formatwizard-read-kind = Soort
formatwizard-read-tags = Etikette
formatwizard-read-origin = Gemaak in
formatwizard-read-size = Grootte
formatwizard-also = { $format } lees ook hierdie lêer. Hierdie formaat sal eerste probeer word.
formatwizard-library =
    { $files ->
        [one] { $files } lêer
       *[other] { $files } lêers
    } in { $packs ->
        [one] { $packs } pak
       *[other] { $packs } pakke
    } het 'n naam wat dit neem. Van { $tried } wat probeer is, lees dit { $read }.
formatwizard-library-none = Geen lêer in die biblioteek het 'n naam wat dit neem nie.
formatwizard-share = Deel dit
formatwizard-share-hint = 'n Zip van die formaat, hierdie lêer as sy voorbeeld en wat die voorbeeld as lees, uitgelê soos Hoard se repository, om in te stuur sodat almal dit kry. Haal eers enigiets in die voorbeeld uit wat nie gedeel moet word nie.
formatwizard-sample = Voorbeeld om te deel
formatwizard-download = Laai { $file } af
formatwizard-close = Sluit
formatwizard-use = Gebruik dit hier
formatwizard-cancel = Kanselleer
settings-unreal-editor-what = { unreal-epic }
settings-unreal-download = Laai die vooraf saamgestelde Linux x86-64-redigeerder in Hoard se gereedskapgids af. Laat tientalle GB vir die argief en installasie toe.
settings-unreal-github-step-link-go = Hoe om hulle te koppel
settings-unreal-github-step-token = Maak 'n GitHub-token (classic) met slegs read:packages gemerk.
settings-unreal-github-step-token-go = Maak 'n token
settings-unreal-github-user = GitHub-gebruikersnaam
settings-unreal-github-token = Token
settings-unreal-github-token-kept = Gestoor (tik 'n nuwe een om dit te vervang)
settings-unreal-github-save = Stoor aanmelding
settings-unreal-github-forget = Ontkoppel
settings-unreal-github-saved = GitHub-aanmelding gestoor; probeer weer aflaai
settings-unreal-github-forgotten = GitHub ontkoppel
settings-unreal-github-from-server = Hierdie bediener het ook 'n eie aanmelding gekry (GHCR_TOKEN_FILE of DOCKER_CONFIG); dit word gebruik wanneer niks hier gestoor is nie.
settings-unreal-github-connect = Koppel GitHub…
settings-unreal-github-connect-title = Koppel GitHub
settings-unreal-github-connect-why = Epic deel Unreal Editor met GitHub-rekeninge wat aan Epic Games gekoppel is. Hoard vra net om pakkette te lees.
settings-unreal-github-sign-in = Meld aan met GitHub
settings-unreal-github-enter-code = Ná die klik maak GitHub in ’n nuwe oortjie oop. Voer hierdie kode daar in.
settings-unreal-github-waiting = Wag vir GitHub…
settings-unreal-github-expired = Daardie kode het verval.
settings-unreal-github-denied = Die aanmelding is by GitHub gekanselleer.
settings-unreal-github-failed = Kon nie ’n kode van GitHub kry nie.
settings-unreal-github-again = Kry ’n nuwe kode
settings-unreal-github-before = Voor jy begin
settings-unreal-github-before-what = Koppel GitHub aan jou Epic Games-rekening en aanvaar die EpicGames-uitnodiging wat GitHub vir jou e-pos.
settings-unreal-github-use-token = Gebruik eerder ’n token
settings-unreal-github-use-sign-in = Meld eerder met GitHub aan
settings-unreal-github-no-password = Geen wagwoord bereik Hoard nie
# Shown once GitHub is connected; $user is the GitHub user name.
settings-unreal-github-connected = Gekoppel as { $user }; probeer weer aflaai
# $user is the GitHub user name Unreal Editor is downloaded as.
settings-unreal-github-as = Gekoppel as { $user }
settings-unreal-github-as-what = Unreal Editor word as hierdie GitHub-rekening afgelaai.
settings-unreal-github-none = GitHub is nie gekoppel nie
settings-unreal-github-none-what = Nodig om die redigeerder af te laai.
settings-unreal-github-change = Verander…
settings-unreal-image = Unreal-weergawe of beeld
settings-unreal-project = Unreal-projek (opsioneel)
settings-unreal-project-what = As jou redigeerder vir een projek saamgestel is, gee daardie projek se naam of .uproject-lêer. Uitvoere gebruik dan die projek se inpropkeuses. Die projek self word nie oopgemaak of verander nie.
settings-editor-path = Voer die uitvoerbare lêerpad van jou geïnstalleerde { $tool } in. Outomatiese installasie is slegs in Docker beskikbaar.
error-unreal-image = Voer ’n Unreal 5-weergawe, ’n Epic dev/dev-slim-weergawe-etiket of ’n Epic SHA-256-beeldverwysing in.
error-github-no-app = Hierdie bediener het geen GitHub-app om deur aan te meld nie; gebruik eerder ’n token.
error-github-unreachable = Kan GitHub nie bereik nie.
# $reason is GitHub's own explanation, in English.
error-github-refused = GitHub het die aanmelding geweier: { $reason }

## Fab account sync

fab-title = Fab
fab-what = { store-wizard-help }
fab-login = Meld aan met Epic
fab-paste = { fab-code-invalid }
fab-sync = { store-wizard-open }
fab-pause = { upload-cancel }
fab-counts = In tou: { $imported } · Onveranderd/oorgeslaan: { $skipped } · Misluk: { $failed }
fab-code-invalid = Plak authorizationCode of die JSON van Epic se aanmeldblad.
fab-signin-failed = Epic-aanmelding het misluk. Maak die aanmeldblad weer oop vir ’n nuwe kode.
fab-sync-failed = { store-wizard-failed }
news-explorer-navigation-title = { explorer-title }
news-explorer-navigation-body = Sleep met links + regs om te skuif · Met ware grootte laai groter modelle van verder weg.

## Store account and catalog imports

stores-itch = Voer gekoopte itch.io-batepakke met jou API-sleutel in. Speletjies en gereedskap word oorgeslaan.
stores-catalog = { store-wizard-help }
stores-blenderkit = Voer jou geboekmerkte modelle en HDRI’s met jou BlenderKit API-sleutel in. Betaalde bates vereis toegang op jou rekening; tonele en prosedurele materiale word oorgeslaan.
stores-start = { settings-ai-connect }
stores-invalid = Kontroleer die API-sleutel en invoeropsies.
stores-connect-failed = Kon nie koppel nie. Kontroleer jou API-sleutel en netwerkverbinding.
stores-sync-failed = { store-wizard-failed }
server-issues-server = Bedienerfoute
server-issues-server-blurb = Onverwagte bedienerfoute en bedryfswaarskuwings. Sluit hierdie besonderhede in wanneer jy ’n fout rapporteer.
store-wizard-open = Kies items
store-wizard-new = Kies nuwes
store-wizard-known = Voorheen ingevoer
store-wizard-fresh = Nuut
store-wizard-review = Hersien invoer
store-wizard-import = Voer gekose items in
store-wizard-back = Terug
store-wizard-more = Wys meer
store-wizard-help = Kies items vir ’n eenmalige invoer. Nuwe items is by verstek gekies. Hoard onthou vorige invoere selfs ná verwydering of afmelding. Niks sinkroniseer outomaties nie.
store-wizard-force = Voer die gekose vorige invoere weer in: vervang al hul bates en wysigings, en herstel verwyderde lêers.
store-phase-catalog = Lees die biblioteek…
store-phase-download = Laai af…
store-phase-inspect = Kontroleer draagbare bates…
store-phase-extract = Pak uit…
store-wizard-failed = Invoer kon nie voltooi nie. Kontroleer die verbinding of meld weer aan.
news-store-import-title = Meer winkels in Hoard
news-store-import-body = Voer Fab- en itch.io-aankope, Poly Haven- en ambientCG-katalogusse en BlenderKit-boekmerke in via Instellings → Byvoeg. { store-wizard-help }
store-wizard-progress = { $bytes } · { $seconds } · { upload-files-of }
store-import-items = Items: { $done } / { $total }
quicky-intro = ’n Eenmalige skakel om aan ’n assistent of ’n spanmaat te gee. Wie dit opeis, kry hul eie token, wat verdwyn sodra dit ongebruik gelaat word.
quicky-summary = { $role } · eis op binne { $minutes } · verwyder ná { $days } sonder gebruik
quicky-options = Opsies
quicky-made = { $name }: stuur hierdie skakel aan wie ook al toegang moet kry. Dit werk een keer, tot { $at }.
quicky-limits = Gebruik 1–1440 minute om op te eis en 1–365 dae van onaktiwiteit.
quicky-invalid = Hierdie skakel het verval, is herroep of is reeds opgeëis.
quicky-minutes = Minute om op te eis
quicky-days = Dae sonder gebruik
quicky-make = Maak ’n vinnige skakel
quicky-expires = Wag om opgeëis te word, tot { $at }
quicky-idle-note = Verwyder ná { $days } dae sonder gebruik.
quicky-claim-hint = Eis een keer op om jou toegangstoken te ontvang. Kopieer dit voordat jy hierdie bladsy verlaat.
quicky-claim = Eis token op
unreal-epic = Koppel Epic onder Pakke byvoeg → Fab. Outomaties laai die Linux-redigeerder af en voer hangende uitvoere uit.
quicky-title = Vinnige skakel
quicky-link = Die vinnige skakel
quicky-api = API
news-quicky-access-title = { quicky-title }
news-quicky-access-body = { quicky-intro }
news-unreal-project-title = Unreal Editor
news-unreal-project-body = { unreal-epic } { unreal-browser-help } { settings-unreal-project-what }
https-browser-http = Hierdie blaaier is via HTTP verbind.
https-proxy = ’n Instaanbediener of tonnel verskaf HTTPS vir hierdie blaaier.
https-server = Hoard se HTTPS
unreal-browser-link = Epic ZIP-aflaaiskakel
unreal-browser-help = As Epic ’n blaaierkontrole vereis, kopieer die Linux ZIP-aflaaiskakel vanaf sy webwerf. Die skakel word nie gestoor nie.
news-measured-views-title = { measured-heading }
news-measured-views-body = ’n Model se bladsy wys dit van ses kante oor ’n metrieke rooster, met sy grootte, ’n geraaide materiaal en gewig, en ’n knoppie onder elke aansig om daardie kant die voorkant te maak. Agente kry dieselfde prent oor MCP.
news-pack-cards-title = Pakke as kaarte
news-pack-cards-body = Die pakkebladsy wys elke pak as ’n kaart met ’n groot voorblad en ’n balk van wat dit bevat, soort vir soort. ’n Pak wys sy status net terwyl dit nie gereed is nie, en die filters pas op een ry, agter Filters op ’n foon.
news-quiet-tags-title = Net etikette wat iets vernou
news-quiet-tags-body = Die kantbalk laat ’n etiket weg wat elke resultaat reeds het, soos sfx terwyl jy na klanke kyk; een wat jy gekies het, bly. Bo die rooster word grepe wat op hul lêer se teël gestapel is apart van ondersteunende lêers getel.
news-tidier-title = ’n Netter skerm
news-tidier-body = Die boonste balk, die onderkant van ’n bate se besonderhede en die balk vir gekose bates pas elk op een ry, met die res onder ⋯. Voorskoue begin met die bate se duimnael in plaas van ’n leë blok.
news-take-stacks-title = ’n Lêer se grepe op een teël
news-take-stacks-body = As een lêer baie animasiegrepe bevat, wys blaai hulle as een teël met hoeveel daar is. Soek ’n greep op sy naam, of kies Wys almal in sy besonderhede.
news-model-fronts-title = Sien modelle van voor
news-model-fronts-body = ’n Knoppie bo die biblioteek wys elke model van die kant wat as sy voorkant gestel is, sodat een wat verkeerd kyk, uitstaan.
news-hoardignore-title = Laat lêers uit ’n pak weg
news-hoardignore-body = Sit ’n .hoardignore-lêer in ’n pak se gids, geskryf soos ’n .gitignore, en Hoard laat die lêers wat dit noem uit die biblioteek weg. Hulle bly waar hulle is.
observations-heading = Geleer terwyl dit gebruik is
observations-what = Wat agente en mense uitgevind het terwyl hulle hierdie bate gebruik het, gehou vir die volgende een. Hoe seker elkeen is, kom van hoeveel dieselfde gesê het.
observations-everywhere = oral
observations-agree =
    { $count ->
        [one] { $count } het dit gesê
       *[other] { $count } het dit gesê
    }
observations-disagree =
    { $count ->
        [one] { $count } het anders gesê
       *[other] { $count } het anders gesê
    }
observations-others = ook gesê: { $values }
observations-all =
    { $count ->
        [one] { $count } waarneming
       *[other] Al { $count } waarnemings
    }
observations-retract = Trek terug
observations-retract-title = Neem dit terug: dit bly gelys, gemerk as teruggetrek, en word uitgelaat uit wat bekend is
observations-retracted = teruggetrek
observations-promote = Maak dit ’n veld
observations-promote-title = Stel die bate se eie “{ $key }”-veld hierop
observations-promoted = { $key } is nou { $value }
observations-load-failed = Kon nie laai wat geleer is nie: { $error }
observations-failed = Kon dit nie verander nie: { $error }
observations-evidence = Bewys:
error-observation-key = ’n Waarneming het ’n sleutel nodig, soos “pivot” of “clearance_m”.
error-observation-value = ’n Waarneming het ’n waarde nodig, hoogstens { $most } karakters as JSON.
error-observation-not-found = Daar is geen waarneming { $id } op hierdie bate nie.
news-observations-title = Agente onthou wat hulle leer
news-observations-body = Wanneer ’n agent iets uitvind terwyl hy ’n bate gebruik (waar sy spilpunt is, hoeveel ruimte dit nodig het, dat dit teen ’n muur moet staan), kan hy dit oor MCP neerskryf, en die volgende agent sien dit by die bate. Elke bate se bladsy lys dit onder “Geleer terwyl dit gebruik is”.
placement-heading = Plasing
placement-what = Waar dit staan en wat daarop kan staan, uit sy vorm uitgewerk vir agente wat tonele uitlê. Hulle korrigeer dit, en skryf neer hoeveel ruimte dit nodig het, as waarnemings.
placement-working = Besig om dit uit te werk…
placement-failed = Kon nie uitwerk waar dit staan nie: { $error }
placement-footprint = Voetspoor
placement-contact = plekke wat die vloer raak: { $count }
placement-pivot = sy oorsprong is { $height } bo sy laagste punt
placement-clearance = Ruimte nodig
placement-side-front = voor
placement-side-back = agter
placement-side-left = links
placement-side-right = regs
placement-side-top = bo
placement-surfaces = Oppervlakke wat goed kan hou
placement-surface-size = { $width } × { $depth }
placement-surface-height = { $height } hoog
placement-clear-above = { $height } vry bo
placement-open-above = oop bo
placement-not-usable = kan niks hou nie
placement-corrected = reggestel
placement-none = Geen plat plek wat na bo wys nie.
news-placement-title = Waarop ’n model staan, en wat daarop staan
news-placement-body = Hoard werk ’n model se voetspoor uit en die plat plekke wat kleiner goed kan hou (hul hoogte, bruikbare grootte en die ruimte bo) vir agente wat tonele uitlê, oor MCP met get_placement en op ’n model se blad onder Plasing. Agente korrigeer dit, en skryf neer hoeveel ruimte ’n model nodig het, as waarnemings.
news-download-fold-title = Die aflaaiknoppies kom laaste en vou weg
news-download-fold-body = In ’n bate se besonderhede staan die aflaaiknoppies nou aan die einde van die lys, ná alles anders, en vou tot by hul opskrif toe. Hierdie blaaier onthou of jy hulle toegevou gelaat het.
news-pieces-title = Elke stuk van ’n stel is ’n model op sy eie
news-pieces-body = ’n Modellêer van aparte, benoemde stukke, soos ’n stel rekwisiete, wys nou elke stuk as ’n model op sy eie: alleen gevind, geteken, gemeet en afgelaai, en weer uitgesny wanneer die lêer verander.
