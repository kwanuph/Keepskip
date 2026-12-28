<p align="center">
  <img src=".github/images/logo.png" width="168" alt="The Keepskip logo: a stack of three acrylic picture cards with two round eyes">
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/images/wordmark-dark.svg">
    <img src=".github/images/wordmark.svg" height="44" alt="Keepskip">
  </picture>
</p>

<p align="center">
  Go through the photos, videos, screenshots and notes piled up on your computer, one at a time.
</p>

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/images/home-dark.webp">
    <img src=".github/images/home.webp" alt="The home screen, with unsorted files scattered across a desk above a row of colored folders">
  </picture>
</p>

Keepskip looks through the folders you pick and lays everything out on one desk. You decide what happens to each file: put it in a folder, set it aside for a minute, skip it, or delete it. Nothing on your disk changes until you say so.

## Download

Get Keepskip for Windows 11 or macOS 12.3 and later from the [latest release](https://github.com/kwanuph/Keepskip/releases/latest). It isn't signed with a paid certificate yet, so both systems stop it the first time you open it.

- **Windows:** if you see "Windows protected your PC", click **More info**, then **Run anyway**.
- **Mac:** drag Keepskip to Applications and open it once. When macOS blocks it, go to **System Settings > Privacy & Security**, scroll down and click **Open Anyway**.

The Mac version is new and has had less testing than the Windows one. It hasn't been tested on an Intel Mac yet.

## Sorting

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/images/sort-dark.webp">
    <img src=".github/images/sort.webp" alt="A photo of a lake in the middle of the screen, with files kept on the left and folders along the bottom">
  </picture>
</p>

| | Key | What it does |
| :-- | :-- | :-- |
| **Keep** | <kbd>←</kbd> | Sets the file aside on the left until you make up your mind |
| **Skip** | <kbd>→</kbd> | Sends it to the back of the line |
| **Add** | <kbd>Enter</kbd> | Puts it in the suggested folder. You can also drag it onto any other folder |
| **Delete** | <kbd>Delete</kbd> | Marks it for deletion. You go over the list once more before anything is removed |
| **Undo** | <kbd>Ctrl</kbd> <kbd>Z</kbd> | Takes back the last step, from any screen |

To work through one part of your computer at a time, click **Folders to sort** and choose the folders you want. The folder each file is in is shown at the top while you sort, and clicking it opens that folder.

You can drag files instead of using the keyboard, change the keys in Settings, or sort in batches: by event, or by file type. Folder suggestions come from the date, the place and the folder a file was in.

## A closer look

<table>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset=".github/images/view-dark.webp">
        <img src=".github/images/view.webp" alt="A photo opened large, with zoom controls below it">
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset=".github/images/video-dark.webp">
        <img src=".github/images/video.webp" alt="A video playing, with the playback speed menu open">
      </picture>
    </td>
  </tr>
  <tr>
    <td>Zoom in on photos and page through PDFs.</td>
    <td>Play videos and recordings from any point, from 0.5× to 3× speed.</td>
  </tr>
</table>

## What happens to your files

Sorting leaves the originals where they are. Folders exist only inside Keepskip, so one photo can be in several of them without being copied.

Images and other files that belong to programs, development projects and saved web pages are left out, and Keepskip won't delete or move them. You can see which folders were left out, and why, at the bottom of the **Folders to sort** list.

Deleted files go to the Recycle Bin, or to the Trash on a Mac. If a drive has neither, Keepskip warns you before the files are gone for good.

If you want the real folders to match, you can turn on moving for the locations you choose. Keepskip shows you the list first, and you can move the files back afterwards.

Files that are only in the cloud show up as previews. A video or recording is downloaded when you play it, not before.

Your files and everything you sort stay on your computer. Keepskip has no account to sign in to and no server to upload to.

## What it can read

| Type | Formats |
| :-- | :-- |
| Photos | JPEG, PNG, HEIC, WebP, GIF, TIFF, AVIF and RAW files from most cameras |
| Videos and recordings | MP4, MOV, MKV, WebM, AVI, M4A, MP3, WAV and others |
| Documents | PDF, Word, Excel, PowerPoint, Pages, Numbers, Keynote, HWP |
| Notes | Text and Markdown files, Obsidian vaults, Apple Notes on a Mac, Sticky Notes on Windows, and exports from Evernote, Notion and Google Keep |

It works with any folder or drive, including the OneDrive, iCloud, Dropbox and Google Drive folders on your computer.

The app itself speaks English, Korean, Japanese, Chinese (Simplified and Traditional), Spanish, French and German.

## Building from source

You need [Node.js](https://nodejs.org) 22, [Rust](https://rustup.rs) 1.89 or later, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system. Building on a Mac needs macOS 12.3 or later.

```sh
git clone https://github.com/kwanuph/Keepskip.git
cd Keepskip/app
npm install
npm run dev     # run the app
npm run build   # make an installer
```

The installer ends up in `app/src-tauri/target/release/bundle`. To run the tests, use `cargo test --lib` in `app/src-tauri`.

The interface is plain JavaScript in `app/ui`, and everything that touches files is Rust in `app/src-tauri/src`.

## License

Keepskip is made by Antimeridian and released under the [Mozilla Public License 2.0](LICENSE). The bundled fonts are under the [SIL Open Font License](app/ui/fonts/OFL.txt). Photos in the screenshots are from [Unsplash](https://unsplash.com).
