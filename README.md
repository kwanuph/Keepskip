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
  Sort the photos, videos, screenshots and notes piled up on your computer, one at a time.
</p>

<p align="center">
  <a href="https://github.com/kwanuph/Keepskip/releases/latest"><b>Download for Windows and Mac</b></a>
  &nbsp;&nbsp;
  <a href="#getting-started">Getting started</a>
  &nbsp;&nbsp;
  <a href="#what-happens-to-your-files">Your files</a>
  &nbsp;&nbsp;
  <a href="#questions">Questions</a>
</p>

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/images/home-dark.webp">
    <img src=".github/images/home.webp" alt="The home screen, with unsorted files scattered across a desk above a row of colored folders">
  </picture>
</p>

Keepskip is a free desktop app for Windows and macOS. It collects the unsorted files from the folders you choose and shows them to you one by one. For each file you decide whether to put it in a folder, delete it, or come back to it later.

The folders are real folders on your computer. When you add a file to one, the file moves there, and undoing puts it back where it was. Files are deleted only after you've checked the list and pressed the button, and they go to the Recycle Bin or the Trash.

## Download

| | Requires | File |
| :-- | :-- | :-- |
| **Windows** | Windows 11, 64-bit | `Keepskip_x.y.z_x64-setup.exe` |
| **Mac** | macOS 12.3 or later, Apple silicon or Intel | `Keepskip_x.y.z_universal.dmg` |

Both are on the [latest release](https://github.com/kwanuph/Keepskip/releases/latest) page.

- **On Windows**, run the installer. It isn't code-signed yet, so Windows may show "Windows protected your PC". Click **More info**, then **Run anyway**.
- **On a Mac**, open the disk image and drag Keepskip to Applications. It's signed and notarized by Apple. The first time you open it, click **Open** when macOS says it came from the internet.

The Mac version has had less testing than the Windows one, and it hasn't been tried on an Intel Mac yet.

## Getting started

1. **Choose what to sort.** Pick the kinds of files you want, such as photos or screenshots, then the folders to load them from. Only the folders you choose are read.
2. **Follow the tutorial.** The first time you start sorting, Keepskip walks you through each button with example pictures. You can replay it from Settings.
3. **Sort.** Look at the file in the middle, then drag it, click a button or press a key.
4. **Delete what you don't need.** When you're ready, open **To delete** on the home screen, check the files once more and delete them.

You can stop at any point. **Continue sorting** on the home screen takes you back to the file you were on.

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/images/tour-dark.webp">
    <img src=".github/images/tour.webp" alt="The tutorial, with a speech bubble pointing at the Keep button and explaining what it does">
  </picture>
</p>

If you'd rather not go through everything by hand, click **Sort automatically** on the home screen. See [Automatic sorting](#automatic-sorting).

## Sorting

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/images/sort-dark.webp">
    <img src=".github/images/sort.webp" alt="A photo of a lake in the middle of the screen, with files kept on the left and folders along the bottom">
  </picture>
</p>

| | Key | What it does |
| :-- | :-- | :-- |
| **Keep** | <kbd>←</kbd> | For files you can't decide on yet. They wait on the left and come back after the rest are sorted. |
| **Skip** | <kbd>→</kbd> | Moves on to the next file without deciding. Skipped files go to the end. |
| **Add** | <kbd>Enter</kbd> | Moves the file into the suggested folder. To use another folder, drag the file onto it or click it. |
| **Delete** | <kbd>Delete</kbd> | Adds the file to the delete list. It isn't deleted yet. |
| **Undo** | <kbd>Ctrl</kbd> <kbd>Z</kbd> | Takes back the last thing you did. Press it again to go back further. |

More shortcuts: <kbd>1</kbd> to <kbd>9</kbd> add the file to a folder in the bottom row, and <kbd>F</kbd> opens the file large. On a Mac, use <kbd>⌘</kbd> instead of <kbd>Ctrl</kbd>. You can change the shortcuts in Settings.

- **Suggested folders.** Keepskip suggests a folder based on the date, the place and the folder the file came from.
- **In groups or by type.** Instead of going one by one, you can sort everything from the same event together, or go through one type of file at a time.
- **Similar photos.** Shots of the same thing taken within a minute are stacked, so you can pick the good ones and delete the rest together.
- **One part at a time.** Click **Folders to sort** to work on only some of your folders. The folder each file is in is shown at the top.

### Automatic sorting

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/images/auto-dark.webp">
    <img src=".github/images/auto.webp" alt="The result of automatic sorting, with six suggested folders and a button to sort 25 files">
  </picture>
</p>

Keepskip can suggest a folder for all of your unsorted files at once. It goes by the folders you've already sorted into, the folder each file came from, the date and place a photo was taken, and the type of file. It also finds photos that are nearly the same and suggests keeping only the best one.

You see the result before anything moves. Open a folder to check or leave out files, rename it, or turn it off. When you confirm, the files move into their folders and the extra photos go to the delete list. One undo takes all of it back.

This runs on your computer. No photos are uploaded.

### Folders and deleting

<table>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset=".github/images/folder-dark.webp">
        <img src=".github/images/folder.webp" alt="An open folder of photos from Lisbon, arranged by date">
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset=".github/images/delete-dark.webp">
        <img src=".github/images/delete.webp" alt="The delete window, with the number of files, their total size and where they will go">
      </picture>
    </td>
  </tr>
  <tr>
    <td>Open a folder to rename it, merge it with another one, or see where its files are on your disk.</td>
    <td>Before anything is deleted, you see how many files there are, how much space they take up and where they'll go.</td>
  </tr>
</table>

### Photos, videos and documents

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
    <td>Play videos and recordings from any point, at 0.5× to 3× speed.</td>
  </tr>
</table>

## What happens to your files

**Sorting.** Adding a file to a folder moves the original into that folder on your computer. You can use folders you already have or make new ones, and Settings lets you choose where new ones go. A file that would overwrite another one gets a number added to its name instead. Undo, or **Remove from folder**, moves the file back to where it was.

**Deleting.** Files go to the Recycle Bin on Windows or the Trash on a Mac, and you can restore them from there. If a drive has neither, Keepskip tells you before the files are gone for good.

**Notes in other apps.** Notes from Apple Notes, Sticky Notes and similar apps can be sorted in Keepskip, but the notes themselves stay in their app.

**Files that belong to programs.** Images and other files used by programs, development projects and saved web pages are left out, and Keepskip won't delete or move them. The bottom of the **Folders to sort** list shows which folders were left out and why.

**Files in the cloud.** Files that are only in the cloud show up as previews. A video or recording is downloaded when you play it, not before.

This is an early version, so keep a backup of anything you can't afford to lose.

## Privacy

Your files, and everything you do with them, stay on your computer. Keepskip has no accounts and no analytics.

It goes online for one thing. Once a day it asks GitHub for the latest version number, so it can tell you when there's an update. Nothing about you or your files is sent, and you can turn this off in Settings. Updates are never installed on their own. If Microsoft Edge WebView2 is missing, the Windows installer downloads it from Microsoft.

## Supported files

| Type | Formats |
| :-- | :-- |
| Photos | JPEG, PNG, HEIC, WebP, GIF, TIFF, AVIF and RAW files from most cameras |
| Videos and recordings | MP4, MOV, MKV, WebM, AVI, M4A, MP3, WAV and others |
| Documents | PDF, Word, Excel, PowerPoint, Pages, Numbers, Keynote, HWP |
| Notes | Text and Markdown files, Obsidian vaults, Apple Notes on a Mac, Sticky Notes on Windows, and exports from Evernote, Notion and Google Keep |

Keepskip works with any folder or drive, including OneDrive, iCloud, Dropbox and Google Drive folders on your computer.

The app is in English, Korean, Japanese, Simplified and Traditional Chinese, Spanish, French and German. The Japanese, Chinese, Spanish, French and German translations haven't been checked by native speakers yet, so corrections are welcome.

## Questions

<details>
<summary><b>Where are the folders I make in Keepskip?</b></summary>

They're ordinary folders on your computer. A new one goes in the location of the file you're sorting, unless you choose another place in Settings. To see it, open the folder in Keepskip and click **Open in File Explorer**, or **Open in Finder** on a Mac.
</details>

<details>
<summary><b>I made folders in version 0.1.6 or earlier. What happens to them?</b></summary>

In those versions folders existed only in Keepskip. The first time you open 0.1.7, they become real folders and the files you put in them move there. A message tells you how many files moved. If a file was in more than one folder, it goes into one of them.
</details>

<details>
<summary><b>I pressed Delete. Is the file gone?</b></summary>

Not yet. It's on the delete list, which you can open with **To delete** on the home screen. You can put files back from there. Once you delete them from the list, they're in the Recycle Bin or the Trash.
</details>

<details>
<summary><b>What's the difference between Keep and Skip?</b></summary>

Keep is for a file you want to think about. It stays in view on the left, and you can click it to bring it back at any time. Skip just moves the file to the end of the line. Neither one changes the file.
</details>

<details>
<summary><b>Why is one of my folders missing?</b></summary>

It may look like it belongs to a program or a project. Click **Folders to sort** and look at the bottom of the list for the folders that were left out and the reason.
</details>

<details>
<summary><b>Will I lose my sorting when I update?</b></summary>

No. Install the new version over the old one, and your folders and everything you've sorted stay as they were.
</details>

## Feedback

If something doesn't work, or you'd like Keepskip to do something it doesn't, please [open an issue](https://github.com/kwanuph/Keepskip/issues). For a problem, include your version of Keepskip (it's in Settings), your version of Windows or macOS, and what you were doing when it happened. Before you attach a screenshot, check that it doesn't show files you'd rather keep private.

## Building from source

You need [Node.js](https://nodejs.org) 22, [Rust](https://rustup.rs) 1.89 or later, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system. Building on a Mac requires macOS 12.3 or later.

```sh
git clone https://github.com/kwanuph/Keepskip.git
cd Keepskip/app
npm install
npm run dev     # run the app
npm run build   # make an installer
```

The installer ends up in `app/src-tauri/target/release/bundle`.

`npm run dev` uses the same records as an installed copy of Keepskip. To work with test files instead, set `KEEPSKIP_DATA` to an empty folder for the records and `KEEPSKIP_HOME` to a folder of sample files before you run it.

| Folder | What's in it |
| :-- | :-- |
| `app/ui` | The interface, in plain JavaScript and WebGL. No framework. |
| `app/ui/lang` | Translations, one file per language. The English text is the key. |
| `app/src-tauri/src` | Everything that reads, moves or deletes files, in Rust. |
| `.github/workflows` | The Windows and Mac builds, including tests on clean machines. |

Run the tests with `cargo test --lib` in `app/src-tauri`. They create their own sample files in a temporary folder.

## License

Keepskip is made by Antimeridian and released under the [Mozilla Public License 2.0](LICENSE). The bundled fonts are under the [SIL Open Font License](app/ui/fonts/OFL.txt). Photos in the screenshots are from [Unsplash](https://unsplash.com).
