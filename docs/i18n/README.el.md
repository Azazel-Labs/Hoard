<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/zf9ncS4EW)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· Ελληνικά&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">Κάθε πακέτο στοιχείων που έχετε, με αναζήτηση, προεπισκόπηση και ένα κλικ μακριά από το παιχνίδι σας.</h3>

Το Hoard είναι μια αυτοφιλοξενούμενη βιβλιοθήκη για στοιχεία παιχνιδιών. Ρίξτε μέσα ένα zip, ένα πακέτο Unity, μια λήψη
από το Fab ή έναν φάκελο με δέκα χιλιάδες αρχεία, και το Hoard πιάνει δουλειά. Τα μοντέλα περιστρέφονται σε 3D με τις
υφές τους, οι σκόρπιοι χάρτες υφών γίνονται υλικά, οι ήχοι σχεδιάζουν τις κυματομορφές τους, τα φύλλα sprite παίζουν τα
animations τους και όλα παίρνουν ετικέτες, ώστε να τα βρίσκετε πληκτρολογώντας `footsteps gravel` ή `rigged low-poly`.
Έπειτα καταλήγουν στο Godot, στο Unity ή στο Unreal μαζί με ό,τι χρειάζονται.

Χωρίς συνδρομή, χωρίς ανέβασμα στο cloud κανενός, χωρίς χρέωση ανά χρήστη: ένα image Docker στον δικό σας διακομιστή, ή
μια εφαρμογή στον δικό σας υπολογιστή, και είναι δικό σας. Σκεφτείτε το σαν ένα κατάστημα στοιχείων χωρίς ταμείο.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="Η βιβλιοθήκη του Hoard: μοντέλα 3D σε πλέγμα, τα μεγαλύτερα πρώτα (ένας σαρωμένος γκρεμός, η κάψουλα του Apollo 11, πλοία, το Littlest Tokyo), με το ρόβερ Perseverance της NASA ανοιχτό στην προεπισκόπηση 3D δίπλα στις ετικέτες και τις λήψεις του" src="../img/hero-light.webp">
</picture>

### Δείτε τα πάντα πριν τα χρησιμοποιήσετε

Τα μοντέλα ανοίγουν σε 3D με τις υφές, τα υλικά και τα animations τους. Τα FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM, 3MF, STL και
voxel διαβάζονται από το ίδιο το Hoard, χωρίς εγκατεστημένη εφαρμογή 3D· τα αρχεία Blender περνούν μέσα από ένα headless
Blender και τα πακέτα Unreal δείχνουν τι αποθήκευσε γι' αυτά ο επεξεργαστής, χωρίς Unreal. Οι μικρογραφίες σχεδιάζονται
στον διακομιστή, με το ίδιο κάδρο κάθε φορά, ώστε ένα ολόκληρο πακέτο να διατρέχεται με μια ματιά.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="Ένα κράνος πιλότου σε πλήρη σελίδα: μια μεγάλη προβολή 3D δίπλα στις πληροφορίες, τις ετικέτες, τα υλικά και τις λήψεις του" src="../img/page-light.webp">
</picture>

Ο εξερευνητής πλεγμάτων απλώνει όλα τα μοντέλα που βρίσκει μια αναζήτηση σε ένα δάπεδο για να πετάτε ανάμεσά τους: όσα
είναι κοντά φορτώνουν σε 3D, οι χαρακτήρες με animation κινούνται και όσα είναι μακριά εμφανίζονται ως οι μικρογραφίες
τους. Κάθε animation ενός αρχείου γίνεται ξεχωριστό στοιχείο, με μικρογραφία που κινείται, και παίζει πάνω στον
χαρακτήρα του.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="Ο εξερευνητής πλεγμάτων: μοντέλα και χαρακτήρες με animation στέκονται σε σειρές πάνω σε ένα δάπεδο, καθένα με μια ετικέτα με το όνομά του" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="Ένα πλέγμα από animations ως κινούμενες μικρογραφίες των χαρακτήρων τους, με έναν χορό από motion capture ανοιχτό να παίζει πάνω σε μια γυναίκα με κοστούμι δίπλα στις ετικέτες και τις λήψεις του" src="../img/animation-light.webp">
</picture>

### Οι σκόρπιοι χάρτες υφών γίνονται υλικά

Τα `Rock_BaseColor.png`, `Rock_Normal.png` και `Rock_Roughness.png` γίνονται ένα υλικό Rock πάνω σε μια φωτισμένη
σφαίρα. Το Hoard καταλαβαίνει την ονοματοδοσία των Megascans, Poly Haven, ambientCG, Substance και Unreal, μαζί με τους
πακεταρισμένους χάρτες, καθώς και τα αρχεία `.mat` του Unity. Η προβολή πλήρους οθόνης δείχνει ένα υλικό σε σφαίρα, κύβο
ή επίπεδο, στην πραγματική του κλίμακα, και κάθε χάρτης ανάβει και σβήνει χωριστά.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="Ένα υλικό από τούβλα στην προβολή πλήρους οθόνης, πάνω σε σφαίρα, με διακόπτες για τους χάρτες χρώματος, normal, τραχύτητας και ύψους" src="../img/material-light.webp">
</picture>

### Φύλλα sprite που παίζουν

Οι άτλαντες από TexturePacker, Starling, libGDX, Cocos2d και Godot γίνονται ένα φύλλο sprite που παίζει τα animations
του και απαριθμεί τα sprites του. Κατεβάστε το επανασυσκευασμένο για όποια μηχανή χρησιμοποιείτε: δέκα μορφές, και η
καθεμία παίρνει μόνο ό,τι μπορεί να χωρέσει.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="Ένα φύλλο sprite χαρακτήρα σε πλήρη σελίδα, με ένα από τα animations του να παίζει δίπλα στις ετικέτες και τις μορφές λήψης του" src="../img/sheet-light.webp">
</picture>

### Ήχοι που βλέπετε

Κάθε ήχος παίρνει μια κυματομορφή χρωματισμένη ανάλογα με το πόσο φωτεινός ακούγεται, ώστε ένα κοφτό χτύπημα και μια
μακριά ατμόσφαιρα να μοιάζουν διαφορετικά πριν καν τα ακούσετε. Διαβάζονται τα μεταδεδομένα βιβλιοθηκών ήχου (κατηγορίες
UCS, πεδία Soundminer και BaseHead, σημεία loop, τέμπο, θεμελιώδης νότα), και η μουσική MIDI και tracker αποδίδεται ώστε
να παίζει όπως κάθε άλλος ήχος.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="Ένα πλέγμα ηχητικών εφέ σχεδιασμένων ως χρωματιστές κυματομορφές, με ένα ανοιχτό να δείχνει τη συσκευή αναπαραγωγής, τις ετικέτες και τα takes του" src="../img/sound-light.webp">
</picture>

### Αναζήτηση που ξέρει τι είναι το καθετί

Το Hoard βάζει μόνο του ετικέτες σε όλα, εκτός σύνδεσης: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`,
`license:cc0`, και μια κατηγορία από ένα δέντρο στοιχείων παιχνιδιών. Αναζητήστε με λέξεις, με χρώμα ή με το τι δείχνει
μια εικόνα, και ζητήστε από οποιαδήποτε υφή ή ήχο «Περισσότερα σαν αυτό». Συνδέστε το με οποιοδήποτε μοντέλο συμβατό με
OpenAI, τοπικό ή φιλοξενούμενο, και γράφει επίσης ονόματα και περιγραφές.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="Μια αναζήτηση για «wood»: ένα ξύλινο τραπέζι, φλοιός, σανίδες και μια ξύλινη επιφάνεια μαζί, με φίλτρα κατά είδος και ετικέτα δίπλα τους" src="../img/search-light.webp">
</picture>

### Κατευθείαν στη μηχανή σας

- **Πρόσθετα μηχανών** για Godot 4, Unity, Unreal Engine 5 και Lumina: περιηγηθείτε στη βιβλιοθήκη μέσα από τον επεξεργαστή και
  πατήστε Προσθήκη στο έργο. Το μοντέλο έρχεται με τις υφές του, στη σωστή θέση, ήδη εισηγμένο.
- **`hoard sync`** φέρνει σε ένα έργο ακριβώς τα αρχεία που αυτό ορίζει, κλειδωμένα σε ένα lockfile, ώστε κάθε μέλος της
  ομάδας και κάθε μηχάνημα build να παίρνει τα ίδια bytes.
- **Λήψη ως** GLB, PNG, WAV, MP3 ή μορφή φύλλου sprite, με μετατροπή τη στιγμή της λήψης και ονόματα υφών σύμφωνα με τη
  σύμβαση του στούντιό σας.
- **Πράκτορες AI** αναζητούν, εξετάζουν και φέρνουν στοιχεία μέσω MCP, και μπορούν να κάνουν οτιδήποτε άλλο κάνει
  η πύλη, με τα δικαιώματα του λογαριασμού ή του token με το οποίο συνδέονται.

### Αποθηκευμένα μία φορά, με ασφάλεια

Κάθε αρχείο αποθηκεύεται μία φορά με βάση το hash BLAKE3 του, έτσι η ίδια υφή σε πέντε πακέτα πιάνει τον χώρο μίας, και
καμία αλλοίωση δεν περνά απαρατήρητη. Κρατήστε τα σε τοπικό δίσκο ή σε οποιοδήποτε bucket S3. Οι φάκελοι στους οποίους
στρέφετε το Hoard διαβάζονται, δεν αλλάζουν ποτέ. Λογαριασμοί, tokens μόνο για ανάγνωση, ενιαία σύνδεση (single
sign-on), HTTPS και HTTP/3 είναι ενσωματωμένα.

### Ή απλώς στον υπολογιστή σας

Δεν έχετε διακομιστή; Η εφαρμογή επιφάνειας εργασίας για Windows, macOS και Linux είναι η ίδια βιβλιοθήκη σε δικό της
παράθυρο. Εγκαταστήστε την, επιλέξτε έναν φάκελο και λειτουργεί εκτός σύνδεσης: χωρίς λογαριασμούς, κωδικούς πρόσβασης ή
ρυθμίσεις διακομιστή, τίποτα στο οποίο να έχει πρόσβαση το υπόλοιπο δίκτυο, και τα κλειδιά που πληκτρολογείτε
φυλάσσονται στην κλειδοθήκη του συστήματος. Οι νέες εκδόσεις κατεβαίνουν στο παρασκήνιο και εγκαθίστανται όταν την
κλείνετε.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="Η εφαρμογή επιφάνειας εργασίας του Hoard σε παράθυρο των Windows: τα μοντέλα της βιβλιοθήκης σε πλέγμα, με το Littlest Tokyo ανοιχτό στην προεπισκόπηση 3D δίπλα στις ετικέτες και τις λήψεις του" src="../img/desktop-light.webp">
</picture>

<sub>Η βιβλιοθήκη επίδειξης είναι κυρίως έργα CC0: μοντέλα από το [Poly Haven](https://polyhaven.com) (glTF και USD),
σαρώσεις από τη [NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) και το
[Smithsonian](https://3d.si.edu), το Flight Helmet από τα
[δείγματα glTF της Khronos](https://github.com/KhronosGroup/glTF-Sample-Assets), επιφάνειες από το
[ambientCG](https://ambientcg.com), ήχοι, φύλλα sprite και γραμματοσειρές από το [Kenney](https://kenney.nl) και
χαρακτήρες με animation από το [Quaternius](https://quaternius.com). Επίσης το
[Littlest Tokyo](https://www.artstation.com/artwork/1AGwX) του Glen Fox (CC BY 4.0), καθώς και άνθρωποι μαζί με το
motion capture τους από το [Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) (MIT). Το
`node web/scripts/readme-images.mts` δημιουργεί αυτές τις εικόνες και την κάρτα κοινωνικών δικτύων.</sub>

## Εγκατάσταση της εφαρμογής επιφάνειας εργασίας

Κατεβάστε την από την [τελευταία έκδοση](https://github.com/Azazel-Labs/Hoard/releases/latest): το `-setup.exe` για
Windows, το `.dmg` για macOS σε Apple silicon, το `.AppImage` ή το `.deb` για Linux. Στα Windows εγκαθίσταται μόνο για
εσάς, χωρίς να ζητά δικαιώματα διαχειριστή. Τα προγράμματα εγκατάστασης δεν έχουν υπογραφεί ακόμη από την Apple ή τη
Microsoft, οπότε τα Windows ρωτούν πριν εκτελέσουν το πρόγραμμα εγκατάστασης (Περισσότερες πληροφορίες → Εκτέλεση
οπωσδήποτε) και το macOS πριν ανοίξει την εφαρμογή την πρώτη φορά (System Settings → Privacy & Security → Open Anyway).

Την πρώτη φορά που ανοίγει, ρωτά πού θα μπει η βιβλιοθήκη. Όλα τα υπόλοιπα βρίσκονται στις Ρυθμίσεις, όπως σε έναν
διακομιστή.

Από εκεί και πέρα ενημερώνεται μόνη της, χωρίς να χρειάζεται να πατήσετε τίποτα: μια νέα έκδοση κατεβαίνει στο
παρασκήνιο και εγκαθίσταται όταν την κλείσετε, οπότε την επόμενη φορά που θα ανοίξετε το Hoard θα είναι ήδη η νέα
έκδοση. Ένα `.deb` ενημερώνεται με την εγκατάσταση του επόμενου.

## Εγκατάσταση με Docker

Το Hoard διατίθεται ως μία εικόνα για amd64 και arm64: `ghcr.io/azazel-labs/hoard`. Αποθηκεύστε το παρακάτω ως
`compose.yml` (είναι το [deploy/compose.yml](../../deploy/compose.yml)):

```yaml
services:
  hoard:
    container_name: hoard
    image: ghcr.io/azazel-labs/hoard:latest
    restart: unless-stopped
    volumes:
      - hoard-config:/config      # database, Settings, backups: small, back it up
      - hoard-library:/library    # your files: big, put it on the disk with room
      - hoard-cache:/cache        # thumbnails, uploads in progress, Blender/ffmpeg: fast disk, can be rebuilt
    ports:
      - "4627:4627"

volumes:
  hoard-config:
  hoard-library:
  hoard-cache:
```

Κάθε volume μπορεί αντί γι' αυτό να είναι ένας φάκελος σε όποιον δίσκο του ταιριάζει: το `/mnt/big/hoard:/library`
βάζει τα αρχεία σας στον μεγάλο δίσκο, ενώ η βάση δεδομένων μένει μικρή και εύκολη στη δημιουργία αντιγράφων
ασφαλείας. Οι φάκελοι που προσαρτάτε δεν χρειάζονται chown: το Hoard αναλαμβάνει τα `/config` και `/cache` και
εκτελείται ως ο κάτοχος του `/library` (ορίστε τα `PUID` και `PGID` για να επιλέξετε χρήστη μόνοι σας).

Έπειτα ξεκινήστε το:

```sh
docker compose up -d        # open http://<host>:4627
```

Η πρώτη επίσκεψη σας ζητά να δημιουργήσετε λογαριασμό και μετά ανοίγει μια σύντομη αρχική ρύθμιση που ρωτά πού θα
βρίσκεται η βιβλιοθήκη σας. Προτείνει το `/library`, το παραπάνω volume· επιλέξτε το και ρίξτε ένα πακέτο στην πύλη.
Περισσότερες τοποθεσίες προστίθενται αργότερα, από τις **Ρυθμίσεις → Τοποθεσίες βιβλιοθήκης**:

- **Μια βιβλιοθήκη που φυλάει το Hoard** παίρνει αντίγραφα όσων μεταφορτώνετε ή εισάγετε. Στην καθεμία τσεκάρετε τους
  τύπους αρχείων που δέχεται (ήχος σε έναν δίσκο, μοντέλα σε άλλον), και μία είναι η τοποθεσία για όλα τα υπόλοιπα.
  Η αλλαγή του τι δέχεται μια τοποθεσία ισχύει για τα νέα αρχεία· η **Μετακίνηση αποθηκευμένων αρχείων ώστε να
  ταιριάζουν** μετακινεί όσα είναι ήδη αποθηκευμένα. Η **Κατάργηση** μετακινεί πρώτα τα αρχεία μιας τοποθεσίας στις
  άλλες, ανά τύπο, και την καταργεί μόλις αδειάσει. Κάθε αρχείο ελέγχεται με βάση το hash του πριν διαγραφεί το παλιό
  αντίγραφο. Μια τοποθεσία της οποίας ο δίσκος έχει χαθεί μπορεί να καταργηθεί ούτως ή άλλως, και τότε τα αρχεία της
  εμφανίζονται ως ελλείποντα.
- **Ένας παρακολουθούμενος φάκελος** είναι ένας φάκελος με πακέτα που έχετε ήδη. Κάθε φάκελος μέσα του γίνεται ένα
  πακέτο, που ευρετηριάζεται εκεί όπου βρίσκεται. Το Hoard δεν αλλάζει, δεν μετακινεί και δεν διαγράφει ποτέ τίποτα
  εκεί. Αν θέλετε, προσαρτήστε τον μόνο για ανάγνωση. Το Hoard τον εξετάζει κατά την εκκίνηση και κάθε 15 λεπτά μετά
  (ή όταν πατάτε **Σάρωση τώρα**), εντοπίζοντας νέους φακέλους, αρχεία που προστέθηκαν σε ένα πακέτο ή αφαιρέθηκαν από
  αυτό, και πακέτα των οποίων ο φάκελος έχει χαθεί. Ένας φάκελος που ξαφνικά είναι άδειος ή απρόσιτος θεωρείται δίσκος
  που δεν έχει προσαρτηθεί, και τα πακέτα του διατηρούνται. Ένα πακέτο του οποίου ο φάκελος λείπει διατηρείται για
  τρεις ημέρες, με τις ετικέτες και τις σημειώσεις του, σε περίπτωση που ο φάκελος επιστρέψει. Ό,τι διαγράφετε
  οριστικά από ένα παρακολουθούμενο πακέτο μένει διαγραμμένο όταν ο φάκελος σαρωθεί ξανά, παρόλο που τα αρχεία του
  βρίσκονται ακόμη εκεί.

Τοποθεσία είναι οποιοσδήποτε φάκελος βλέπει ο διακομιστής, οπότε στο Docker προσαρτήστε τον πρώτα στο container.

**Ενημέρωση.** Η κεφαλίδα εμφανίζει ένα σήμα όταν υπάρχει νεότερη έκδοση. Εκτελέστε `docker compose pull && docker compose up -d`
για να την πάρετε· το Hoard αναβαθμίζει τη βάση δεδομένων του κατά την εκκίνηση, αφού πρώτα αποθηκεύσει ένα αντίγραφο
στο `/config/backups`. Αλλάξτε την ετικέτα της εικόνας σε `:1.3` για να παίρνετε μόνο διορθωτικές εκδόσεις. Για
αυτόματη ενημέρωση χωρίς να επανεκκινείται το Hoard στη μέση μιας μεταφόρτωσης, δώστε στις
**Ρυθμίσεις → Συντήρηση → Ενημερώσεις** μια διεύθυνση για κλήση: το Hoard την καλεί μόλις κυκλοφορήσει μια έκδοση και
δεν γίνεται τίποτα (το HTTP API του Watchtower, ένα webhook του Portainer, ένα script· δείτε το
[docs/DEPLOYMENT.md](../DEPLOYMENT.md#updating)).

**GPU (προαιρετικά).** Το Hoard δημιουργεί τις μικρογραφίες των μοντέλων 3D στη GPU όταν βλέπει μία και με λογισμικό
όταν δεν βλέπει. Η σελίδα των πακέτων δείχνει ποιο από τα δύο (`GPU: ...` ή `No GPU found`). Για να περάσετε τη GPU
στο container, προσθέστε το overlay για το υλικό σας:

```sh
# NVIDIA: needs the NVIDIA driver and the NVIDIA Container Toolkit on the host
docker compose -f compose.yml -f compose.gpu-nvidia.yml up -d

# Intel or AMD, including integrated graphics: needs /dev/dri on the host
echo "RENDER_GID=$(getent group render | cut -d: -f3)" >> .env
docker compose -f compose.yml -f compose.gpu-dri.yml up -d
```

Πάρτε και τα δύο overlays από το [deploy/](../../deploy/). Βάζουν επίσης στη GPU τον τοπικό διακομιστή μοντέλων (Ετικέτες με AI). Τα αρχεία σε NAS, ο χώρος αποθήκευσης S3, η απομακρυσμένη πρόσβαση μέσω Cloudflare
ή Tailscale και τα αντίγραφα ασφαλείας περιγράφονται στο [docs/DEPLOYMENT.md](../DEPLOYMENT.md).

## Δημιουργία από τον πηγαίο κώδικα

```sh
# Server (stable Rust via rust-toolchain.toml, MSRV 1.100; rustup installs it automatically)
cargo build --release
(cd web && npm ci && npm run build)
./target/release/hoardd                      # http://127.0.0.1:4627

# Try it with a generated sample pack (textures, PBR set, sprites, audio, glTF/OBJ/GLB models, CC0 license)
python3 tools/make_sample_pack.py /tmp/sample       # needs Pillow + numpy; ffmpeg optional
./target/release/hoard --token <token> upload /tmp/sample/forest-starter-kit.zip   # make the token in Settings → Account
```

Ή ρίξτε το zip στην πύλη.

## Το υπόλοιπο αυτού του README

Τι συμβαίνει σε ένα πακέτο, πώς φέρνετε στοιχεία σε μια μηχανή παιχνιδιών, τα πακέτα Unreal, η αναζήτηση, τα credits,
το MCP, η αποθήκευση, το HTTPS, η διαμόρφωση, η ασφάλεια, οι λογαριασμοί, το API, καθώς και βασικά στοιχεία και
αριθμοί περιγράφονται στο [αγγλικό README](../../README.md).

## Μεταφράσεις

Η πύλη και τα μηνύματα του διακομιστή του Hoard διατίθενται σε 31 γλώσσες, που επιλέγονται στις Ρυθμίσεις → Εμφάνιση
(από προεπιλογή, η γλώσσα του προγράμματος περιήγησης). Οι πρώτες μεταφράσεις έγιναν με τη βοήθεια μηχανής· οι
διορθώσεις από φυσικούς ομιλητές είναι ευπρόσδεκτες. Το [docs/translations.md](../translations.md) εξηγεί πώς.

## Κοινότητα

Ερωτήσεις, ιδέες ή κάτι να δείξετε; Περάστε να πείτε ένα γεια στο [Discord της Azazel Labs](https://discord.gg/zf9ncS4EW). Τα σφάλματα και τα αιτήματα λειτουργιών καλύτερα ως [issues στο GitHub](https://github.com/Azazel-Labs/Hoard/issues), όπου δεν χάνονται.

## Άδεια χρήσης

[MIT No Attribution](../../LICENSE) (MIT-0): χρησιμοποιήστε, αντιγράψτε, τροποποιήστε και αναδιανείμετε το Hoard για
οποιονδήποτε σκοπό, χωρίς να χρειάζεται να διατηρήσετε τη σημείωση πνευματικών δικαιωμάτων. Τα πακέτα στοιχείων που
αποθηκεύετε στο Hoard διατηρούν τις δικές τους άδειες.
