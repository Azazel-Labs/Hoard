# Installing Hoard

[Overview](../README.md) · [Reference](REFERENCE.md)

## Install the desktop app

Download it from the [latest release](https://github.com/Azazel-Labs/Hoard/releases/latest): the `-setup.exe` for
Windows, the `.dmg` for macOS on Apple silicon, the `.AppImage` or `.deb` for Linux. On Windows it installs for you
alone, without asking for an administrator. The installers aren't signed by Apple or Microsoft yet, so Windows asks
before running the installer (More info → Run anyway) and macOS before opening the app the first time (System Settings
→ Privacy & Security → Open Anyway).

The first time it opens, it asks where the library goes. Everything else is in Settings, as on a server.

After that it keeps itself up to date, with nothing to click: a new release downloads in the background and installs
when you quit, so the next time you open Hoard it's the new version. A `.deb` is updated by installing the next one.

## Install with Docker

Hoard ships as one image for amd64 and arm64: `ghcr.io/azazel-labs/hoard`. Save this as `compose.yml` (it's
[deploy/compose.yml](../deploy/compose.yml)):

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

Each volume can be a folder on whichever disk suits it instead: `/mnt/big/hoard:/library` puts your files on the big
disk, while the database stays small and easy to back up. Folders you mount need no chown: Hoard takes over
`/config` and `/cache` and runs as whoever owns `/library` (set `PUID` and `PGID` to pick a user yourself).

Then start it:

```sh
docker compose up -d        # open http://<host>:4627
```

The first visit asks you to make an account, then opens a short setup that asks where your library lives. It suggests `/library`, the volume above; pick
it and drop a pack onto the portal. More locations come later, from **Settings → Library locations**:

- **A library Hoard keeps** gets copies of what you upload or import. Each one ticks the kinds of files it takes
  (audio on one disk, models on another), and one is the catch-all for the rest. Changing what a location takes
  applies to new files; **Move stored files to match** moves what's already stored. **Remove** moves a location's
  files to the others first, by kind, and removes it once it's empty. Each file is checked against its hash before
  the old copy is deleted. A location whose disk is gone can be removed anyway, and its files then show as missing.
- **A watched folder** is a folder of packs you already have. Each folder inside it becomes a pack, indexed where it
  sits. Hoard never changes, moves or deletes anything there. Mount it read-only if you like. Hoard looks through it
  at startup and every 15 minutes after (or when you press **Scan now**), picking up new folders, files added to or
  removed from a pack, files edited where they sit (a size or modified time that changed, then contents that hash
  differently: each is read again, keeping its tags and notes, and its thumbnail and previews are made again), and
  packs whose folder is gone. Most rescans only check each pack's folders for a changed modified time, so a big
  library on a slow share isn't read file by file every time; a file edited where it sits is noticed at startup, on
  **Scan now** or by the once-a-day look at every file. A folder that's suddenly empty or unreachable is taken for a
  disk that isn't mounted, and its packs are kept. A pack whose folder is missing is kept for three days, with its
  tags and notes, in case the folder comes back. A folder renamed keeps its pack, found by the files it holds. Anything you delete for good from a watched pack stays deleted when
  the folder is rescanned, even though its files are still there.
- **Leaving files out.** A `.hoardignore` file in a pack's folder (or any folder in it) lists files Hoard shouldn't
  index, one pattern a line, read like a `.gitignore`: `views/` leaves out every folder named `views`, `/renders/*.png`
  the PNGs in that one folder, `**/*.tmp` every `.tmp` file, and `!` brings one back. They stay where they are, so
  whatever else uses them keeps working; their assets go at the next scan, and an edited `.hoardignore` is noticed
  like a new file. It works in uploaded packs too.

A location is any folder the server can see, so in Docker, mount it into the container first.

**Updating.** The header shows a badge when a newer release exists. Run `docker compose pull && docker compose up -d`
to take it; Hoard upgrades its database on start, saving a copy in `/config/backups` first. Change the image tag to
`:1.3` to get patch releases only. To update automatically without restarting Hoard mid-upload, give
**Settings → Maintenance → Updates** an address to call: Hoard calls it once a release is out and nothing is going on
(Watchtower's HTTP API, a Portainer webhook, a script; see [docs/DEPLOYMENT.md](../docs/DEPLOYMENT.md#updating)).

**GPU (optional).** Hoard renders 3D model thumbnails on the GPU when it can see one, and in software when it can't.
The packs page shows which (`GPU: ...` or `No GPU found`). To pass the GPU through, add the overlay for your
hardware:

```sh
# NVIDIA: needs the NVIDIA driver and the NVIDIA Container Toolkit on the host
docker compose -f compose.yml -f compose.gpu-nvidia.yml up -d

# Intel or AMD, including integrated graphics: needs /dev/dri on the host
echo "RENDER_GID=$(getent group render | cut -d: -f3)" >> .env
docker compose -f compose.yml -f compose.gpu-dri.yml up -d
```

Get both overlays from [deploy/](../deploy/). They also put the local model server (AI tagging) on the GPU. Files on a NAS, S3 storage, remote access through Cloudflare
or Tailscale, and backups are covered in [docs/DEPLOYMENT.md](../docs/DEPLOYMENT.md).
