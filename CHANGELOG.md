# Changelog

## [2.4.0] - December 2026

**Summary:** Pausable file transfers that can continue after an interruption, a recycle bin and a file shelf inside the app, 7z, RAR and tar archives that open like folders, bulk rename, undo history, search filters, media details, RAW photos, image zoom in Quick View, a tool that shows what keeps a file in use, much faster startup and search indexing, and an experimental replacement for the Open and Save dialogs on Windows.

- [New Features](#new-features)
  - [Pause, Queue, And Continue Transfers](#pause-queue-and-continue-transfers)
  - [Recycle Bin](#recycle-bin)
  - [File Shelf](#file-shelf)
  - [Archives](#archives)
  - [Bulk Rename](#bulk-rename)
  - [Undo And Redo History](#undo-and-redo-history)
  - [Search Filters](#search-filters)
  - [Media Details](#media-details)
  - [RAW Photos And More Thumbnails](#raw-photos-and-more-thumbnails)
  - [Image Zoom In Quick View](#image-zoom-in-quick-view)
  - [Unlock Files In Use](#unlock-files-in-use)
  - [Pinned Items](#pinned-items)
  - [Open And Save Dialogs](#open-and-save-dialogs)
- [New Settings](#new-settings)
- [New Shortcuts](#new-shortcuts)
- [New Languages](#new-languages)
- [Performance](#performance)
- [UX Improvements](#ux-improvements)
  - [File Operations](#file-operations)
  - [Global Search](#global-search)
  - [Folder Options And Split View](#folder-options-and-split-view)
  - [Drives And Network Locations](#drives-and-network-locations)
  - [Windows Integration](#windows-integration)
  - [macOS](#macos)
  - [Extensions](#extensions)
  - [Accessibility And Right-To-Left Languages](#accessibility-and-right-to-left-languages)
- [UI Improvements](#ui-improvements)
- [Security](#security)
- [Bug Fixes](#bug-fixes)

### New Features

#### Pause, Queue, And Continue Transfers

Control copying and moving from the status center while it runs.

- **Pause and resume**: pause one transfer or all of them, and resume them when you need;
- **Queue**: large transfers on the same drive run one after another instead of slowing each other down; change their order or start one right away;
- **Speed limit**: limit the speed of all transfers together, also while they run;
- **Continue after an interruption**: if the app or the computer stops in the middle of a transfer, or a drive is disconnected, continue where it stopped, or discard the unfinished files and keep the finished ones;
- **Progress by size**: transfers show the amount of data copied, the speed, and the time left, so a single large file no longer looks stuck;
- **Quit safely**: quitting from the tray during a transfer asks whether to quit now or when it is finished;

![transfers](./public/changelog/assets/2.4.0/transfers.webp)

#### Recycle Bin

Open the recycle bin from the sidebar or with `Alt+6` as a regular navigator tab.

- **Restore**: put items back in their original location, or copy and move them somewhere else;
- **Clean up**: delete selected items permanently, or remove everything with `Empty recycle bin`;
- **Details**: see where each item was deleted from and when;
- **Live updates**: the list and the sidebar icon follow changes made in other apps;

On macOS, listing the trash requires Full Disk Access.

![recycle-bin](./public/changelog/assets/2.4.0/recycle-bin.webp)

#### File Shelf

Gather files and folders from different places on the shelf in the sidebar, then copy or move them together.

- **Add items**: drag them onto the shelf from the navigator or from other apps, press `Ctrl+D`, or use `Add to shelf` in the context menu;
- **Use them**: drag items out one by one or together, copy or move them to the open folder, share, or delete them;
- **Keep open**: pin the shelf panel so it stays open while you browse; press `Alt+7` to open or close it;

The shelf keeps its items after a restart.

![shelf](./public/changelog/assets/2.4.0/shelf.webp)

#### Archives

- **More formats**: extract 7z, RAR, and tar archives, including gz, bz2, xz, and zst; create 7z and tar.gz archives in addition to zip. Some RAR archives, such as encrypted ones, need 7-Zip or WinRAR on your computer;
- **Open like folders**: double-click an archive to look inside it, open files, and copy or drag items out without extracting everything. The contents of an archive cannot be changed;

To open archives in their default program instead, turn off `Settings > General > File view > Open archives like folders`.

![open-archive](./public/changelog/assets/2.4.0/open-archive.webp)

#### Bulk Rename

Select several items and press `F2` to rename them all at once.

- **Rules**: combine find and replace (with regular expressions), name patterns with a counter, date, or parent folder, inserting and removing text, and letter case;
- **Live preview**: see every new name before anything changes, with conflicts and invalid names pointed out;
- **Safe**: existing files are never overwritten, items can swap names, and the whole rename is a single undo step;

![bulk-rename](./public/changelog/assets/2.4.0/bulk-rename.webp)

#### Undo And Redo History

Undo is no longer limited to the button in the notification.

- **Undo**: press `Ctrl+Z` to go back through the last 100 file operations: copying, creating, renaming, moving, and moving to trash;
- **Redo**: press `Ctrl+Y` or `Ctrl+Shift+Z` to do them again;
- **Changed items are kept**: undo leaves alone items that have changed in the meantime;

The history is kept until the app is closed. Items that were replaced cannot be brought back.

#### Search Filters

Narrow the results in the global search and in the quick search by adding filters to the query.

- **By kind**: `kind:image`, `kind:video`, `kind:audio`, `kind:document`, `kind:archive`, `kind:code`, `kind:app`, `kind:font`, `kind:folder`;
- **By extension**: `ext:pdf`;
- **Exclude**: add a minus to leave items out, for example `-ext:tmp`;
- **Exact text**: put text in quotes to search for it exactly as typed;

Suggestions appear as you type. In the global search, use a filter without a name to see the newest matching items.

![search-filters](./public/changelog/assets/2.4.0/search-filters.webp)

#### Media Details

See the details of images, videos, and audio files without opening them.

- **Info panel**: dimensions, duration, date taken, camera, lens, exposure, artist, album, codecs, bitrate, and more;
- **List columns**: add `Dimensions`, `Duration`, `Date taken`, `Camera`, `Artist`, `Album`, and `Bitrate` columns and sort by them;
- **Total duration**: select several songs or videos to see how long they are together;

![media-columns-menu](./public/changelog/assets/2.4.0/media-columns-menu.webp)

![media-columns-music](./public/changelog/assets/2.4.0/media-columns-music.webp)

#### RAW Photos And More Thumbnails

- **RAW photos**: DNG, CR2, CR3, NEF, ARW, ORF, RAF, RW2, and other RAW formats now have thumbnails and open in Quick View, using the preview that the camera saves in the file;
- **Windows thumbnails**: files that the app cannot preview itself, such as HEIC, PSD, documents, and HEVC or FLV videos, show the same thumbnails as File Explorer. Some formats need a codec or another app installed;
- **No cropping**: optionally show the whole image or video in grid thumbnails and in the info panel instead of cropping it;

#### Image Zoom In Quick View

- **Zoom**: use the mouse wheel or `+` and `-`; double-click to switch between the fitted size and 100%, or press `0` and `1`;
- **Pan**: drag a zoomed image to move it;
- **Info bar**: a new bar shows the file name, dimensions, size, and position, with zoom and full screen buttons;
- **File strip**: the thumbnail strip is smaller and can be hidden with `T`;
- **TIFF**: TIFF images now open on Windows and Linux;

![quick-view-zoom](./public/changelog/assets/2.4.0/quick-view-zoom.webp)

#### Unlock Files In Use

Find out what keeps a file or folder from being renamed, moved, or deleted.

- **See the processes**: choose `Unlock` in the context menu to list the processes that use the item;
- **Free the item**: end a process, or on Windows close only its handles;
- **From an error**: when an operation fails because an item is in use, the notification has a button that opens the same window;

![unlock](./public/changelog/assets/2.4.0/unlock.webp)

#### Pinned Items

Keep important files and folders at the top of their parent folder with `Pin to top` in the context menu. Favorites can be pinned automatically in the settings.

#### Open And Save Dialogs

Experimental. On Windows, use Sigma File Manager when other apps ask you to open a file, save a file, or select a folder.

- **Tabs and places**: the dialog has the folders you have open in the app as tabs, the recent folders of the calling app, quick access, and drives;
- **Previews**: image requests open as a grid, and selected files show a preview;
- **Name conflicts**: when the file name is already taken, the dialog says so right away and offers a free one;
- **Windows dialog**: you can switch to the regular Windows dialog at any time;

Enable it in `Settings > Experimental > Use Sigma File Manager for Open and Save dialogs`. Not available in the Microsoft Store, portable, and ARM versions. Apps running as administrator and 32-bit apps keep the Windows dialog.

![save-dialog](./public/changelog/assets/2.4.0/save-dialog.webp)

### New Settings

- **When the window is closed**: keep the app running in the tray or quit it;
  `Settings > General > When the window is closed`
- **When the window is opened**: restore previous tabs or start with a default tab;
  `Settings > Tabs > When the window is opened`
- **Copying and moving**: choose whether transfers on the same drive take turns, and set a speed limit;
  `Settings > General > Copying and moving`
- **Animations**: choose short or long animations. Animations are now off by default;
  `Settings > UI appearance > Animations`
- **Pin favorites to the top**: show favorites in a separate section at the top of their parent folder;
  `Settings > General > File view > Pin favorites to the top`
- **Open archives like folders**: look inside archives in the navigator or open them in their default program;
  `Settings > General > File view > Open archives like folders`
- **Grid thumbnail fit**: crop thumbnails to fill the card or show the whole image;
  `Settings > General > File view > Grid thumbnail fit`
- **Image and video fit**: the same choice for the info panel preview;
  `Settings > UI appearance > Info panel > Image and video fit`
- **Watch user folders**: update the search index when other apps change files in your user folders;
  `Settings > Search > Global search > Watch user folders`
- **Download updates automatically**: updates are now downloaded in the background by default, and the app tells you when the installer is ready;
  `Settings > About > App updates > Download updates automatically`
- **Skipped shell extensions**: on Windows, see which context menu extensions of other apps were skipped because they stopped responding, and use them again;
  `Settings > General > Skipped shell extensions`

### New Shortcuts

- **Undo last file operation** (`Ctrl+Z`);
- **Redo last undone file operation** (`Ctrl+Y` or `Ctrl+Shift+Z`);
- **Open recycle bin** (`Alt+6`);
- **Open / close shelf** (`Alt+7`);
- **Add selected items to shelf** (`Ctrl+D`): press again to remove them from the shelf;

### New Languages

- **Hungarian** (`Magyar`): based on the translation by @berrybeten-hash (`Settings > General > Language`);

### Performance

- **Startup**: the window appears sooner, and background work waits until the app is ready;
- **Search indexing**: the index is updated in place instead of being rebuilt, and full scans are several times faster and use a lower priority;
- **Copying and moving**: many small files are copied several at a time;
- **Moving to trash and deleting**: large selections are processed much faster;
- **Folder browsing**: selecting, filtering, and grouping are faster in large folders. Thanks to @Quantum-Quasar for the ideas and benchmarks;
- **Photo thumbnails**: thumbnails of camera photos appear much faster;
- **Folder sizes**: calculated sizes are remembered after a restart;

### UX Improvements

#### File Operations

- **Failed items**: when some items fail, the rest are still processed, and all failed items are listed with the reason;
- **Retry as administrator**: when Windows denies access during a copy or move, retry only the denied items as administrator;
- **Free space**: the app checks the free space before copying;
- **Sleep**: the computer stays awake during long transfers;
- **Permanent delete**: shows progress for each file and can be cancelled in the middle of a large folder;
- **Recycle Bin limits**: on Windows, items that cannot go to the Recycle Bin are found before deleting, and the app explains why;
- **Confirmation**: deleting pinned items or favorites now asks first;
- **Opening several files**: selected files are opened together, so media players get all of them;

#### Global Search

- **Better matches**: files are found by any part of the name, including Chinese and Japanese names, and the closest names are listed first;
- **Fresh results**: file operations in the app update the index right away;
- **Keyboard**: use the arrow keys to select a result and `Enter` to open it;
- **Network and WSL drives**: they are scanned only when you select them;

#### Folder Options And Split View

- **Folder options**: the menu has a new design with full keyboard access;
- **Linked panes**: link or unlink split panes with the button on the divider, separately for each tab;
- **Command palette**: new commands for layout, hidden items, split view, linked panes, and panels;

#### Drives And Network Locations

- **Network locations**: connecting to network shares is now reliable and no longer in alpha. SMB is supported on every system, SSHFS and NFS on Linux and macOS;
- **Server name**: enter a name such as `\\server` in the address bar on Windows to see its shared folders;
- **Reconnected drives**: a tab that could not open a folder on a disconnected drive loads it once the drive is back;
- **Ejecting**: an open folder no longer prevents a drive from being ejected on Windows;

#### Windows Integration

- **OneDrive**: browsing a folder no longer downloads its files, and online-only files are marked with a cloud icon;
- **Photos app**: when you open a picture from the app, Photos and similar viewers can go to the next one in the folder;
- **Outlook**: attachments can be dragged or pasted from classic Outlook;
- **Context menu**: an extension of another app that stops responding no longer freezes the menu;

#### macOS

- **Trash**: files moved to trash can now be restored with undo;
- **Open with**: lists the installed apps that can open the file;
- **Volumes**: unmounted volumes can be mounted from the app;
- **Shortcuts**: labels show the Command, Option, and Shift symbols;
- **Updates**: the app finds and downloads the matching dmg;

#### Extensions

- **Install queue**: install several extensions at once; the waiting ones can be cancelled;
- **Download sizes**: the setup window shows the size of each tool that an extension needs;
- **Uninstall**: asks for confirmation;

#### Accessibility And Right-To-Left Languages

- **Screen readers**: the file list and grid announce names, position, selection, sorting, and item state;
- **Keyboard focus**: `Tab` stops at one item in the file list instead of every one;
- **Right-to-left layout**: menus, sliders, panels, and scroll areas are now laid out correctly in Persian, Hebrew, and Urdu;

### UI Improvements

- **Notifications**: a new design with icons, close buttons, and shorter paths;
- **About page**: the app version, updates, changelog, and project links are in the new `About` tab of the settings; click the version to copy it for bug reports;
- **Backgrounds**: backgrounds fade smoothly from one to another, and those that cannot be downloaded are not offered;
- **User directories**: the navigation panel shows your user directories at the top of the tree;

### Security

- **Security fixes**: fixes for extensions and archives (thanks to @EnisAksu and @adityasunny06help-coder for reporting the problems). Updating is recommended for everyone;

### Bug Fixes

- **Replace**: fixed the original file being lost when replacing it fails;
- **Move between drives**: fixed files added to a folder during the move being deleted with it;
- **Changed files**: fixed files being replaced when they changed after you chose `Replace`;
- **Same names**: fixed a rare case where two copies or two archives that get the same name at the same moment could overwrite each other;
- **Favorites and tags**: fixed them being cleared when the app starts with a drive disconnected, and not following items when a move finishes only partly;
- **Context menu (Windows)**: fixed the wrong command running when several files are selected, for example an archive being created instead of a virus scan;
- **Delete shortcut**: fixed shortcuts such as `Delete` acting on selected files while a menu or popover is open;
- **Back button**: fixed not being able to go back to the folder where a tab was opened;
- **Address bar**: fixed pasted paths being added to the old path, and `Enter` being ignored right after pasting;
- **Denied folders**: fixed the path, tab title, and info panel showing the previous folder when a folder cannot be opened;
- **Rename**: names reserved by Windows, such as `CON`, are now refused, and renaming works on more network drives;
- **Split view**: fixed the divider moving in the wrong direction after switching tabs, and selection problems in split panes;
- **Notifications**: fixed buttons that could not be clicked while a dialog, drawer, or menu is open;
- **Icon theme**: fixed colored file icons turning into plain ones after the first restart of a new installation;
- **Tooltips**: fixed a sidebar tooltip staying over the file list and blocking clicks;
- **Extensions**: fixed an installation in progress being removed when Quick View or Print is opened;
- **Updates**: fixed missed update checks;
- **Security software warnings (Windows)**: search indexing and folder sizes no longer open the folders where Windows keeps saved passwords;
- **Default tags**: fixed their names staying in English in other languages;
- **Translations**: fixed incorrect and missing translations;

---

## [2.3.0] - November 2026

**Summary:** Navigation panel with a folder tree, per-folder view options and grouping, undo for file operations, portable and signed Windows builds, an experimental Chromium build for Linux, redesigned tabs, folder cards and dashboard, faster folder sizes, safer file operations, and stricter extension security.

- [New Features](#new-features)
  - [Navigation Panel](#navigation-panel)
  - [Folder Options And Grouping](#folder-options-and-grouping)
  - [Undo For File Operations](#undo-for-file-operations)
  - [Multi-Range And Keyboard Selection](#multi-range-and-keyboard-selection)
  - [Duplicate Tab](#duplicate-tab)
  - [Separate Split View Tabs](#separate-split-view-tabs)
  - [Windows Portable And Signed Builds](#windows-portable-and-signed-builds)
  - [Linux Chromium Build](#linux-chromium-build)
- [Extensions](#extensions)
  - [Extension Security](#extension-security)
- [New Settings](#new-settings)
- [New Shortcuts](#new-shortcuts)
- [New Languages](#new-languages)
- [UX Improvements](#ux-improvements)
  - [Dashboard](#dashboard)
  - [Clipboard](#clipboard)
  - [Folder Sizes](#folder-sizes)
  - [Quick Access And Tags](#quick-access-and-tags)
  - [Archives](#archives)
  - [Paths, Terminal, And Settings](#paths-terminal-and-settings)
- [UI Improvements](#ui-improvements)
- [Bug Fixes](#bug-fixes)

### New Features

#### Navigation Panel

A resizable panel on the left side of the navigator. Open it with the `Navigation panel` button in the window toolbar.

- **Tree**: browse the folder tree across all drives and locations, in sync with the active pane; expanded parent folders stay pinned at the top while you scroll;
- **Quick access**: see and manage your favorite and tagged items next to the file list;
- **File operations**: tree folders support context menus and drag and drop;
- **Keyboard**: `Ctrl+Left` / `Ctrl+Right` move focus between the panel and the panes; in the tree, the arrow keys move through open folders, `Space` expands or collapses a folder, and `Enter` also opens it in the active pane;

![navigation-panel](./public/changelog/assets/2.3.0/navigation-panel.webp)

#### Folder Options And Grouping

Each folder now remembers its own layout, sorting, grouping, and hidden items setting. Change them in the new `This folder options` menu next to quick search. In split view, each pane has its own menu.

- **Group by**: group items by `Kind` or `Modified`, or choose `None`; group headers are shown in both list and grid layouts;
- **Mixed sorting**: with `None`, folders are no longer kept above files, so sorting by date or size applies to all items;
- **Defaults**: use `Set current options as default` to make a folder's options the default, or `Reset to default settings` to remove the folder's own options;

![folder-options](./public/changelog/assets/2.3.0/folder-options.webp)

![group-by](./public/changelog/assets/2.3.0/group-by.webp)

#### Undo For File Operations

After you rename, move, or trash items, the notification shows an `Undo` button. Undo for trash is not available on macOS. The notification also shows the paths of the affected items, with the old and new paths of renamed and moved ones.

#### Multi-Range And Keyboard Selection

Select several groups of files without losing the current selection.

- **Multiple ranges**: hold `Ctrl+Shift` and click to add another range to the selection;
- **Keyboard selection**: hold `Shift` and press the arrow keys to extend or shrink the selection;

#### Duplicate Tab

Duplicate a tab from its context menu, or press `Ctrl+Alt+T` to duplicate the current one.

#### Separate Split View Tabs

Right-click a split view tab and choose `Separate tabs` to open each pane in its own tab.

![duplicate-and-separate-tabs](./public/changelog/assets/2.3.0/duplicate-and-separate-tabs.webp)

#### Windows Portable And Signed Builds

- **Portable build (experimental)**: run the app without installing it; data is kept in the `sigma-file-manager-data` folder next to the app. Requires the WebView2 runtime, which is included in Windows 11;
- **Portable updates**: the new version is downloaded to the app folder, and you replace the old one yourself; your data folder is kept;
- **Signed builds**: the Windows installer and the portable app are now code-signed, with free signing provided by SignPath.io and a certificate by SignPath Foundation;

#### Linux Chromium Build

An experimental AppImage that bundles Chromium instead of using WebKitGTK, for systems where the regular build is slow. The regular Linux builds are still available.

- **Requirements**: needs X11 or XWayland; the download is larger, about 175 MB;
- **Separate updates**: each AppImage keeps updating to its own version;
- **Portable data**: create a `sigma-file-manager-data` folder next to either AppImage to keep its data there;

### Extensions

#### Extension Security

Extensions are isolated more strictly from the app and from the network.

- **Network access**: extension code can no longer connect to the network directly; requests go through the HTTP API and its list of allowed hosts. Embeds can still load remote images, fonts, and styles;
- **Sidebar pages**: extension HTML pages now run in a sandbox without access to the app or the network;
- **Permissions**: shell command permissions are now checked in the app backend against the installed extension manifest;
- **Downloads**: extension downloads can no longer reach private network addresses through redirects or DNS changes;

### New Settings

- **Startup page**: choose the page to show when the app starts, or reopen the last one;
  `Settings > General > Startup page`
- **Default terminal**: choose the terminal for `Open in terminal` and `Alt+T`, or enter a custom command;
  `Settings > General > Default terminal`
- **Default directory**: choose the folder for new tabs: user home, locations, or a custom folder;
  `Settings > Tabs > Default directory`
- **Group by**: choose the default grouping for all folders;
  `Settings > UI appearance > Group by`
- **Preview automatically**: choose which file types load a preview in the info panel when selected; other types show a `Load preview` button;
  `Settings > UI appearance > Info panel > Preview automatically`
- **Large file limit**: do not automatically preview PDFs and full-size images above this size;
  `Settings > UI appearance > Info panel > Large file limit`
- **Blend with**: blend the background effect with the interface or with a fill color of your choice; `Linear dodge (add)` was added to the blend modes;
  `Settings > UI appearance > Visual effects > Blend with`

![startup-page-setting](./public/changelog/assets/2.3.0/startup-page-setting.webp)

![default-directory-setting](./public/changelog/assets/2.3.0/default-directory-setting.webp)

### New Shortcuts

- **Navigation panel** (`Alt+Q`): show or hide the navigation panel;
- **Info panel** (`Alt+E`): show or hide the info panel;
- **Move between panes** (`Ctrl+Left` / `Ctrl+Right`): selects the item on the same row of the other pane, and now also moves focus to the navigation panel;
- **Switch to next / previous tab** (`Ctrl+Tab` / `Ctrl+Shift+Tab`): switch between open tabs;
- **Duplicate current tab** (`Ctrl+Alt+T`): open a copy of the current tab;
- **Open new tab** (`Ctrl+T`): now opens the default directory, like the plus button in the tab bar, instead of the current directory;

### New Languages

- **Armenian** (`Հայերեն`): full translation (`Settings > General > Language`);

### UX Improvements

#### Dashboard

The dashboard page has a new design with an overview of favorite, tagged, frequent, and recently viewed items.

- **Tag sidebar**: search, create, rename, recolor, delete, and reorder tags;
- **Tagged items**: filter by type, sort, and switch between list and grid layouts;
- **Item cards**: cards show a preview, size, and path, and have a button that opens the containing folder;
- **Confirmation**: clearing a list or deleting a tag now asks for confirmation;

![dashboard-tagged](./public/changelog/assets/2.3.0/dashboard-tagged.webp)

![dashboard-tagged-grid](./public/changelog/assets/2.3.0/dashboard-tagged-grid.webp)

#### Clipboard

- **Items from other apps**: files and images copied in other apps now have their own compact widget that shows the source app;
- **Transfer options**: paste items one by one, paste all of them, or drag them anywhere in the navigator;
- **Clipboard list**: the list of prepared items has a new design with previews, full paths, and file sizes;

![external-clipboard](./public/changelog/assets/2.3.0/external-clipboard.webp)

#### Folder Sizes

Folder sizes are calculated faster and no longer slow down navigation.

- **Visible folders first**: folders on screen get their size first;
- **Parallel calculation**: large folders are scanned by several low-priority threads, and the sizes of child folders are saved along the way;
- **Partial sizes**: when a quick scan runs out of time, the counted size is shown as a minimum, for example `14.2 GB+`;
- **Live progress**: `Get size` shows the size as it grows and can be cancelled at any time;
- **Unreadable folders**: folders that cannot be read are marked instead of showing `0 B`;

![folder-size](./public/changelog/assets/2.3.0/folder-size.webp)

#### Quick Access And Tags

- **Reordering**: drag to reorder sections and items in the quick access panel;
- **Tag order**: drag tags in the tag editor to change the order in which they are displayed;
- **Tags column**: shows as many tags as fit instead of only the first one;

![quick-access-and-tags](./public/changelog/assets/2.3.0/quick-access-and-tags.webp)

#### Archives

- **Conflicts**: extraction asks what to do with files that already exist;
- **Root folder**: `Extract here` now keeps the root folder of the archive;
- **Cleanup**: files left by a failed extraction are removed;

#### Paths, Terminal, And Settings

- **Home path**: `~` is expanded to the home folder in the address bar, in pasted paths, and in the default directory setting;
- **Open in terminal**: the default terminal is shown first in the `Open in terminal` menu, and hints explain how to open any terminal as administrator (hold `Shift`);
- **Settings search**: matching shortcuts now appear in the search results;
- **Info panel**: the navigator remembers whether the info panel is visible;
- **Network drives**: on Windows, moving items to trash from locations without a Recycle Bin asks before deleting them permanently;
- **Data recovery**: damaged settings and workspaces are restored from a backup on launch, with a notification;

![settings-search](./public/changelog/assets/2.3.0/settings-search.webp)

### UI Improvements

- **Tab bar**: tabs sit in one bordered bar and show folder, drive, or search icons; split view tabs show both folders with a divider between them;
- **Folder cards**: grid folder cards have a folder shape and a dot meter that shows the folder size on a KB to TB scale; works with built-in, system, and extension icons;
- **Grid layout**: cleaner layout with consistent spacing;

![tab-bar-redesign](./public/changelog/assets/2.3.0/tab-bar-redesign.webp)

![folder-cards](./public/changelog/assets/2.3.0/folder-cards.webp)

### Bug Fixes

- **Archive extraction**: fixed files being placed outside their folders when an archive has several top-level items;
- **Archive compression**: fixed compression failing on folders that contain broken links or links to folders;
- **Replace**: fixed `Replace` deleting a folder that contains the item being copied or moved;
- **Links**: fixed copying and merging following links instead of keeping them, and broken links that could not be copied, moved, renamed, or deleted;
- **Cancel**: fixed cancelling not stopping a copy in the middle of a large file or a merge;
- **Cut and paste**: fixed cut items being copied instead of moved on Linux and macOS;
- **File names**: fixed backslashes in file names being read as path separators on Linux and macOS;
- **Rename**: fixed inability to rename items by changing only the letter case, and names with path separators being accepted;
- **Moved items**: fixed favorites, tags, history, and tabs keeping the old paths of moved items;
- **SMB shares**: fixed `Move to trash` failing for network folders;
- **Quick search**: fixed dots, dashes, spaces, and other punctuation being dropped from the query;
- **Directory refresh**: fixed panes that show the same folder no longer refreshing when one of them navigates away, and item counts and link statuses blinking;
- **Disconnected drives**: fixed the old file list staying on screen after a drive is unmounted or ejected;
- **Active pane**: fixed clicking the empty area not activating the pane;
- **Custom icons**: fixed custom icons flashing on first load;
- **Sidebar drives**: fixed drives not opening in a new tab with a middle click;
- **Grab cursor**: fixed the cursor staying stuck after a quick tab or column drag;
- **Window state**: fixed broken window size after fullscreen, maximize, and snap, and double-clicking the top of the window not maximizing it;
- **LAN sharing**: fixed large uploads being held in memory;
- **Themes (Linux)**: fixed a crash when changing the theme with compositing disabled;
- **Flatpak (Linux)**: fixed a crash on launch and updated the outdated GNOME runtime;
- **Dates**: fixed empty dates when the system locale is `C`;
- **Translations**: fixed incorrect short labels in many languages;

---

## [2.2.0] - July 2026

**Summary:** System clipboard integration with other apps, box selection, linked split view, link handling, password-protected ZIP archives, native Properties on Windows, extension API expansions, Hebrew language support, and navigator polish.

- [New Features](#new-features)
  - [System Clipboard Integration](#system-clipboard-integration)
  - [Box Selection](#box-selection)
  - [Linked Split View](#linked-split-view)
  - [Link Handling](#link-handling)
  - [Native Properties Window](#native-properties-window)
  - [List View Column Resizing And Reordering](#list-view-column-resizing-and-reordering)
  - [Root Locations Address](#root-locations-address)
- [Extensions](#extensions)
  - [Extension APIs And Views](#extension-apis-and-views)
- [New Settings](#new-settings)
- [New Shortcuts](#new-shortcuts)
- [New Languages](#new-languages)
- [UX Improvements](#ux-improvements)
  - [Archive Extraction](#archive-extraction)
  - [Grid Sorting](#grid-sorting)
  - [Shell Extensions](#shell-extensions)
  - [Session Memory](#session-memory)
  - [Navigator Performance](#navigator-performance)
  - [Home Page And Context Menus](#home-page-and-context-menus)
- [UI Improvements](#ui-improvements)
- [Bug Fixes](#bug-fixes)

### New Features

#### System Clipboard Integration

Copy and paste files, folders, and images between Sigma File Manager and other apps through the system clipboard.

- **Cross-app file transfer**: copy or cut items in SFM and paste them into apps like File Explorer, or paste paths and files copied from other apps into the navigator with `Ctrl+V`;
- **Image paste**: paste images copied from browsers and other apps directly into a folder;
- **Conflict dialogs**: when pasted items already exist, choose `Rename` or `Merge`, and resolve individual file conflicts with Replace, Skip, Keep both, or Apply to all;
- **Clipboard toolbar**: optional toolbar preview for images and file paths copied in other apps;

Toolbar visibility can be controlled in `Settings > UI appearance > Clipboard`. Paste with `Ctrl+V` still works when the toolbar is hidden.

![system-clipboard](./public/changelog/assets/2.2.0/system-clipboard.webp)

#### Box Selection

Drag on empty space in the navigator to select multiple items with a selection box.

- **Modifiers**: hold `Ctrl` or `Shift` to add to the current selection; hold `Alt` to invert;
- **Easier targeting**: optionally increase list padding and grid gaps for more room to start a drag;

Enable in `Settings > General > File view > Enable box selection`.

![box-selection](./public/changelog/assets/2.2.0/box-selection.webp)

#### Linked Split View

New `Linked` split view mode for a simpler column-style workflow: clicking a folder in the first pane shows that folder's contents in the second pane.

The existing independent `Split` mode is unchanged. Choose the mode from the navigator options menu under `Split view mode`, or toggle split view with `Ctrl+S`.

The info panel icon was also updated so it is easier to tell apart from the split view icon.

![linked-split-view](./public/changelog/assets/2.2.0/linked-split-view.webp)

#### Link Handling

Create and inspect filesystem links from the navigator.

- **Create link**: create symbolic links, shortcuts, hard links, and junctions from the context menu (`Create link`);
- **Link columns**: optional list columns for Kind, Links, Link target, and Link status (`Valid`, `Broken`, `Unknown`, `Unsupported`);
- **Open behavior**: directory shortcuts and symlink folders navigate to their targets; other link targets open with the default app;

![link-handling](./public/changelog/assets/2.2.0/link-handling.webp)

#### Native Properties Window

On Windows, open the native system Properties dialog for selected items from the context menu, actions menu, `Alt+Enter`, or `Alt` + double-click.

![native-properties](./public/changelog/assets/2.2.0/native-properties.webp)

#### List View Column Resizing And Reordering

List view columns can be resized and reordered to match how you work.

- **Resize**: drag column edges to change widths;
- **Reorder and visibility**: manage order and visibility from the list header `Columns` popover;
- **Width options**: `Fill available width` and `Set minimum widths`;

![list-column-resize](./public/changelog/assets/2.2.0/list-column-resize.webp)

#### Root Locations Address

A root `Locations` address lists drives and virtual locations for faster switching.

- **Address bar**: go up from a drive root or open `Locations` from the address bar / address editor;
- **Favorites and tags**: Locations can be added to favorites and tagged like other directories;
- **Split view**: especially useful for switching drives between panes without leaving the navigator;

![root-locations-address](./public/changelog/assets/2.2.0/root-locations-address.webp)

### Extensions

#### Extension APIs And Views

Extensions gain more host capabilities and UI building blocks.

- **Local binaries**: configure extension dependencies with auto setup or manually chosen local binaries (`Extensions > Dependencies`);
- **HTTP requests**: extensions can make HTTP requests to hosts allowed by their manifest;
- **View control**: extensions can apply navigator layout and sorting preferences (with the view permission);
- **Clipboard API**: extensions can read and write the clipboard (with permission);
- **List-detail view**: new extension UI pattern with a searchable list and a detail pane;

![extension-local-binaries](./public/changelog/assets/2.2.0/extension-local-binaries.webp)

![extension-dependency-config](./public/changelog/assets/2.2.0/extension-dependency-config.webp)

![extension-list-detail](./public/changelog/assets/2.2.0/extension-list-detail.webp)

![extension-http-api](./public/changelog/assets/2.2.0/extension-http-api.webp)

### New Settings

- **Enable box selection**: drag empty space to multi-select;
  `Settings > General > File view > Enable box selection`
- **Increase file view gaps**: add list padding and larger grid gaps for easier targeting;
  `Settings > General > File view > Increase file view gaps`
- **Keep Quick View window in memory**: keep Quick View loaded so it opens instantly (uses about 200 MB);
  `Settings > General > Performance > Keep Quick View window in memory`
- **Keep Print window in memory**: keep the Print window loaded so it opens instantly (uses about 200 MB);
  `Settings > General > Performance > Keep Print window in memory`
- **Clipboard toolbar for external images**: show the clipboard toolbar for images copied in other apps;
  `Settings > UI appearance > Clipboard`
- **Clipboard toolbar for external paths**: show the clipboard toolbar for file paths copied in other apps;
  `Settings > UI appearance > Clipboard`
- **Dynamic info panel size**: let the info panel size adapt, or turn this off by resizing manually;
  `Settings > UI appearance > Info panel > Dynamic info panel size`
- **Show full-size image in info panel preview**: show full-resolution images in the info panel;
  `Settings > UI appearance > Info panel > Show full-size image in info panel preview`
- **Mute video preview by default**: mute info panel video previews while browsing;
  `Settings > UI appearance > Info panel > Mute video preview by default`
- **Automatically play video previews**: autoplay videos in the info panel when selected;
  `Settings > UI appearance > Info panel > Automatically play video previews`

### New Shortcuts

- **Native Properties** (`Alt+Enter`): open the native Properties window for selected items on Windows;

### New Languages

- **Hebrew** (`עברית`): full translation with right-to-left layout support (`Settings > General > Language`);

### UX Improvements

#### Archive Extraction

ZIP extraction now supports encrypted archives and non-UTF-8 file names.

- **Password-protected ZIP**: enter an archive password when extraction requires it;
- **File name encoding**: choose encoding in `Archive extraction options`, with auto-detect preferred and grouped regional encodings as fallbacks;

![archive-extraction-options](./public/changelog/assets/2.2.0/archive-extraction-options.webp)

![archive-extraction-encoding](./public/changelog/assets/2.2.0/archive-extraction-encoding.webp)

#### Grid Sorting

Grid layout now has its own sort controls in the navigator options menu.

- **Sort by**: Name, Items, Size, Modified, Created, Tags, Kind, Links, and Link status;
- **Direction**: ascending or descending, stored separately from list-view sorting;

![grid-sorting](./public/changelog/assets/2.2.0/grid-sorting.webp)

#### Shell Extensions

The context menu can load modern shell extension actions registered by other apps under `Shell extensions`.

![shell-extensions](./public/changelog/assets/2.2.0/shell-extensions.webp)

#### Session Memory

Scroll positions and active tabs are restored when you switch away from a page or pane and come back during the same session.

#### Navigator Performance

Browsing large folders and media is faster and uses less memory.

- **Cold loading**: faster first load when opening directories;
- **Icon loading**: custom and system icons appear with less delay;
- **List scrolling**: smoother list scrolling in large directories;
- **Media previews**: image, GIF, and video previews are more responsive and use less memory;
- **Indexing**: more stable global search indexing;

#### Home Page And Context Menus

- **Disconnect**: disconnect network or removable mounts from the context menu when supported;
- **Close all duplicates**: tab menu `Close all duplicates` now closes every duplicate path in the workspace, not only duplicates of the current tab;
- **Right-click clear**: right-clicking empty navigator background clears the current selection before opening the background menu;
- **Home actions**: home page context menus close after action clicks, `Open in new tab` opens the navigator, and new tabs scroll into view;
- **Window drag region**: on Linux-style title bars, the drag region extends across toolbar buttons for easier window moving;

![window-drag-region](./public/changelog/assets/2.2.0/window-drag-region.webp)

### UI Improvements

- **Active pane indicator**: clearer active pane marker in the status bar when split view is on;
- **Resizable info panel**: drag to resize the info panel width and the preview/details split;
- **Compact info panel**: denser property layout in the info panel;
- **Context menu actions**: `Edit card` is shown as an action button, with smaller action buttons overall;
- **Navigator styling**: improved adaptive layout, tab active-state styles in split view, and command palette extension view design;
- **RTL layout**: cleaner alignment for right-to-left languages;

![resizable-info-panel](./public/changelog/assets/2.2.0/resizable-info-panel.webp)

![compact-info-panel](./public/changelog/assets/2.2.0/compact-info-panel.webp)

### Bug Fixes

- **Type-to-search**: fixed quick search not activating on non-Latin keyboard layouts;
- **Directory loading**: fixed entries reordering after a directory finishes loading;
- **Custom icons**: fixed custom icons loading with a noticeable delay;
- **Grid cards**: fixed grid layout cards changing size while loading;
- **Grid scrollbar**: fixed the grid scrollbar hiding behind sticky headers;
- **Quick selection**: fixed quick file selection sometimes opening the file;
- **Terminal shortcut**: fixed `Alt+T` opening a terminal for the current directory instead of the selected entry;
- **Open files**: fixed opened files launching from the wrong working directory;
- **SMB shares**: fixed inability to open files on SMB shares;
- **WSL paths**: fixed WSL host UNC path handling on Windows, including `//wsl.localhost` as a virtual distro list;
- **Default file manager**: kept the setting available for direct Windows installations; the Microsoft Store version now shows it as unavailable;
- **AppImage (Linux)**: fixed `Could not create default EGL display: EGL_BAD_PARAMETER`;
- **Extension install (Linux)**: fixed install failures for multi-file dist extensions;
- **Extension details**: fixed overview page alignment styles;
- **Device wake**: fixed the app getting stuck in a loading state after device wake-up;
- **Update notifications**: fixed update notifications appearing for unreleased versions;
- **RTL**: fixed right-to-left layout issues;
- **Translations**: fixed missing and incorrect translation strings;

---

## [2.1.0] - May 2026

**Summary:** Navigator performance improvements, generated thumbnails, extension themes, printing, file previews, new shortcuts, address editor improvements, status center redesign, and tab/navigation polish.

- [New Features](#new-features)
  - [Printing](#printing)
  - [File Drop To Tabs](#file-drop-to-tabs)
  - [File Preview In Info Panel](#file-preview-in-info-panel)
  - [Navigator List Columns](#navigator-list-columns)
- [Extensions](#extensions)
  - [App Themes From Extensions](#app-themes-from-extensions)
  - [Icon Themes From Extensions](#icon-themes-from-extensions)
- [New Settings](#new-settings)
- [New Shortcuts](#new-shortcuts)
- [UX Improvements](#ux-improvements)
  - [Large Directory Performance](#large-directory-performance)
  - [Quick Search](#quick-search)
  - [Address Editor](#address-editor)
  - [Status Center](#status-center)
  - [Navigation And Tabs](#navigation-and-tabs)
  - [Shortcut Management](#shortcut-management)
- [UI Improvements](#ui-improvements)
- [Bug Fixes](#bug-fixes)

### New Features

#### Printing

Print selected files directly from the navigator using the context menu, actions menu, or `Ctrl+O`.

- **Supported formats**: images, PDF, text formats;
- **Quick exit**: close the print view with `Escape`;

![printing](./public/changelog/assets/2.1.0/printing.webp)

#### File Drop To Tabs

Drag files or directories onto tabs to move or copy them into another tab's directory.

- **Drop target tabs**: tabs become drop targets while dragging files in the navigator;
- **Hover activation**: hovering over a tab while dragging can switch to that tab before dropping;
- **Split tabs**: directory tab groups keep their normal drop behavior while preserving split-view tab structure;

![file-drop-to-tabs](./public/changelog/assets/2.1.0/file-drop-to-tabs.webp)

#### File Preview In Info Panel

The info panel can now preview all Quick View-supported file types, not just images and videos.

- **Media previews**: images use generated thumbnails, videos and audio include native controls, and PDFs render inline;
- **Text previews**: text files show a compact decoded preview with a safe size limit;
- **Fallbacks**: unsupported files and folders keep simple icon placeholders;

![info-panel-file-preview](./public/changelog/assets/2.1.0/info-panel-file-preview.webp)

#### Navigator List Columns

List view has more optional columns and better inline metadata control.

- **Created column**: show and sort by creation date;
- **Tags column**: show tags directly in list view and add, remove, or edit tags from the column;

![navigator-list-columns](./public/changelog/assets/2.1.0/navigator-list-columns.webp)

### Extensions

#### App Themes From Extensions

Extensions can now contribute full app color themes. Installed theme extensions appear in the theme selector.

#### Icon Themes From Extensions

Extensions can now contribute navigator icon themes for folders and files.

- **Separate choices**: choose folder and file icon themes independently in `Settings > UI appearance > Icon Theme`;
- **Built-in and extension themes**: use the built-in default/system icon themes or any enabled extension-provided theme;
- **Theme matching**: contributed themes can define icons by file extension, file name, folder name, and expanded folder state;

### New Settings

- **Bold active tab text**: make the active tab title bold (`Settings > Tabs > Tab appearance > Bold active tab text`);

![bold-active-tab-text-setting](./public/changelog/assets/2.1.0/bold-active-tab-text-setting.webp)

### New Shortcuts

- **Toggle split view** (`Ctrl+S`): show or hide split view in the navigator;
- **Restore closed tab** (`Ctrl+Shift+T`): restore the most recently closed tab group;
- **Create file / directory** (`Ctrl+Shift+M` / `Ctrl+Shift+N`): create a new file or directory in the current directory;
- **Print selected file** (`Ctrl+O`): print the selected file;
- **Open copied path** (`Ctrl+Shift+V`): open a valid path from the clipboard;
- **Switch pages** (`Alt+1` - `Alt+5`): switch between Home, Navigator, Dashboard, Settings, and Extensions;
- **Navigate directory history** (`Alt+Left` / `Alt+Right`): go back or forward in navigator history;
- **Navigate to parent directory** (`Alt+Up`): go to the parent directory;
- **Mouse history buttons** (`Mouse Button 4` / `Mouse Button 5`): navigate back and forward with mouse side buttons;

![create-file-directory-shortcuts](./public/changelog/assets/2.1.0/create-file-directory-shortcuts.webp)

![navigator-shortcuts](./public/changelog/assets/2.1.0/navigator-shortcuts.webp)

### UX Improvements

#### Large Directory Performance

Navigation, quick search, and media-heavy folders are more responsive and use less memory.

- **Generated thumbnails**: image and video thumbnails are generated at smaller sizes instead of loading full media into every file card;
- **Progressive images**: grid image cards can show a blurred low-resolution thumbnail before the final thumbnail is ready;
- **Thumbnail cancellation**: thumbnail generation can be cancelled when the folder or visible entries change;
- **Rendering performance**: large directory entries use more efficient rendering and Quick View uses generated thumbnails with a virtual list;

![low-res-image-thumbnail-preview](./public/changelog/assets/2.1.0/low-res-image-thumbnail-preview.webp)

#### Quick Search

Quick search now has 2 modes: passive and active:

- **Passive mode**: acitvates automatically when you start typing. It filters entries without focusing search input and doesn't prevent navigation. 
- **Active mode**: activates with `Ctrl+F`. It focuses search input and prevents navigation but allows more fine-grained control over entered query.

Other changes:

- **Type to filter**: typing alphanumeric keys now always starts quick search (passive mode) in the active pane;
- **Keyboard navigation**: the first matching item is auto-selected;
- **Popover design**: the quick search popover is more compact and avoids covering directory items;

![quick-search](./public/changelog/assets/2.1.0/quick-search.webp)

#### Address Editor

The address editor can now be used as a broader path launcher.

- **Files and directories**: open files as well as directories from the address editor;
- **Frequent paths**: switch to a mode focused on quickly opening frequently used paths;
- **Suggestions**: browse directory entries, exact matches, recent paths, tagged items, user folders, and system drives;
- **Keyboard actions**: navigate backward, forward, upward, and reveal an entry in its parent directory from the editor;

![address-editor](./public/changelog/assets/2.1.0/address-editor.webp)

#### Status Center

The status center is now a compact toolbar widget with clearer operation groups.

- **Active count**: the toolbar button expands into a pill that shows active operation count;
- **Operation groups**: active and completed operations are separated, with completed operations in a collapsible section;
- **Cancel all**: cancel active operations in parallel from the section header;
- **Job cards**: operation cards show clearer type and status labels such as `Copy | Success` or `Archive | Error`;
- **Clipboard recovery**: paste clears the clipboard as soon as a job is queued and restores it if the job fails;

![status-center](./public/changelog/assets/2.1.0/status-center.webp)

#### Navigation And Tabs

Navigator movement and tab behavior are more predictable.

- **Sidebar drives**: clicking a drive in the navigation sidebar opens it in the current tab;
- **Current directory**: the current address part is more pronounced, and its context menu opens from right click on the last address part;
- **Closed tabs**: restored tabs return to their previous position, preserve renamed paths, and redirect deleted paths to home;
- **Responsive layout**: toolbar navigation buttons collapse earlier, split-view address bars move to a second row in very narrow panes, and compact tabs keep consistent height;

![nav-sidebar-drive-current-tab](./public/changelog/assets/2.1.0/nav-sidebar-drive-current-tab.webp)

![current-directory-address-bar](./public/changelog/assets/2.1.0/current-directory-address-bar.webp)

#### Shortcut Management

Shortcut editing now handles conflicts and customization more clearly.

- **Multiple bindings**: assign multiple shortcuts to one action;
- **Unassigned shortcuts**: unassign shortcuts;
- **Conflict replacement**: replace a conflicting shortcut directly from the conflict prompt;
- **Shortcut list menu**: manage shortcuts from a context menu in the shortcuts list;

![shortcut-editor](./public/changelog/assets/2.1.0/shortcut-editor.webp)

#### Drag-and-drop

Allow to start outbound drag by switching apps. Now files can be dragged out with Alt+Tab (not only by cursor leaving window);

### UI Improvements

- **Selection ring**: improved navigator selection ring opacity, offset, pane-header styling, and keyboard focus behavior;
- **Tab bar**: improved tab bar styles and active tab readability;
- **Theme selection**: improved theme selection design;
- **Quick access**: refined quick access panel styling;
- **Splash screen**: added an app splash screen during startup;
- **Popover visibility**: improved visibility for translucent popover elements;
- **Tooltips**: added tooltips to more toolbar buttons;
- **Translations**: improved Japanese and Vietnamese language strings and cleaned up locale structure;

![selection-ring](./public/changelog/assets/2.1.0/selection-ring.webp)

![tab-bar-styles](./public/changelog/assets/2.1.0/tab-bar-styles.webp)

![narrow-window-layout](./public/changelog/assets/2.1.0/narrow-window-layout.webp)

### Bug Fixes

- **Mapped drives**: fixed mapped network drive dnd out is not working;
- **Keyboard scrolling**: fixed the issue with the first row hiding behind the sticky header;
- **Startup freeze**: fixed rare multi-minute startup freezes on Windows caused by slow synchronous system calls during startup and update checks;
- **Archive extraction**: preserved Unix file modes when extracting archives;
- **Extension HTTP**: restored permanent non-2xx response handling and made retry waits cancellable;
- **Command palette**: fixed the command palette toolbar button when its shortcut is customized;
- **Grid range selection**: fixed range selection in grid view selecting entries outside its scope;
- **Context menus**: fixed selected-item and current-directory context menus staying open after action clicks;
- **Shortcut registration**: fixed shortcut registration errors after window reload;
- **Theme application**: fixed selected themes not applying in all windows;
- **macOS moves**: fixed cross-volume move handling on macOS and enabled bundle targets;
- **Default file manager**: made Windows default file manager registry restore safer when enabling fails or when restoring previous system values;

![keyboard-scroll-floating-header](./public/changelog/assets/2.1.0/keyboard-scroll-floating-header.webp)

---

## [2.0.0-beta.3] - April 2026

**Summary:** Extensions system with marketplace, LAN file sharing, quick access menu, zip archives, WSL drives, tag editing, enhanced quick view and search, visual effects improvements, and many UX and stability improvements.

- [New Features](#new-features)
  - [Extensions System](#extensions-system)
  - [Default file manager](#default-file-manager)
  - [LAN Sharing](#lan-sharing)
  - [Quick Access Menu](#quick-access-menu)
  - [Zip Archives](#zip-archives)
  - [WSL Drives Detection](#wsl-drives-detection)
  - [Tag Editing](#tag-editing)
  - [In-App Updates](#in-app-updates)
  - [Copy Path](#copy-path)
  - [Close Duplicate Tabs](#close-duplicate-tabs)
  - [Home & Dashboard Context Menus](#home--dashboard-context-menus)
  - [Visual Effects Mix Blend Mode](#visual-effects-mix-blend-mode)
- [New Settings](#new-settings)
- [New Shortcuts](#new-shortcuts)
- [New Languages](#new-languages)
- [UX Improvements](#ux-improvements)
  - [Quick View Enhancements](#quick-view-enhancements)
  - [Quick Search Enhancements](#quick-search-enhancements)
  - [File Operations](#file-operations)
  - [Visual Effects](#visual-effects)
- [UI Improvements](#ui-improvements)
- [Bug Fixes](#bug-fixes)

### New Features

#### Extensions System

Full extension system with open marketplace.

- **Marketplace**: browse, install, and manage extensions from the marketplace;
- **Local installation**: you can install extensions from local folder;
- **Command palette**: new way to activate app and extension commands;
- **Capabilities**: extensions can register local and global shortcuts, context menu items, settings, whole pages, and commands;
- **Versioning**: you can install different versions of extensions and enable auto update;
- **Localization**: extensions can provide translations for different langauges;
- **Binary management**: extensions can use binaries (ffmpeg, deno, node, yt-dlp, 7z, and any other existing binary);
- **Sandboxed execution**: extensions run in isolated ESM sandboxes with granular permissions;

![extensions-1](./public/changelog/assets/beta-3/extensions.jpg)

#### Default file manager

You can now make SFM the default file manager on Windows (`Settings > Experimental`). When this setting is enabled, most system file actions will be routed to SFM:

- File Explorer app icon;
- `Ctrl+E` shortcut;
- Reveal file in folder;
- Show downloads (when you download a file in browser);
- Terminal commands: "start {path}", "code {path}", etc.
- And more;

Native system views like "Recycle Bin", "Control panel", and such deeply integrated programs are delegated back to native File Explorer. 

#### LAN Sharing

Share and stream files and directories over your local network directly from the app.

Access LAN sharing from the toolbar button in the navigator or from the context menu on any file or directory. When a share is active, a QR code and shareable URLs are displayed. Two modes are available:

- **Stream**: stream files and directories to any device on your network via a web browser;
- **FTP**: share files over FTP for direct access from other apps. You can both download and upload files from and to the computer from other device;

![lan-sharing](./public/changelog/assets/beta-3/lan-sharing.jpg)

#### Quick Access Menu

The "Dashboard" button in the sidebar now acts as a quick access menu. Hovering over it opens a panel showing your Favorites and Tagged items.

All items in the panel are real directory entries - you can drag and drop items in and out, open context menus with right click, and perform any standard file operations.

Can be disabled in `Settings > UI appearance > Open quick access panel on hover`.

![quick-access.jpg](./public/changelog/assets/beta-3/quick-access.jpg)

#### Zip Archives

Compress and extract zip archives directly from the file browser actions menu:

- **Extract**: extract a `.zip` file to the current directory or to a named folder;
- **Compress**: compress selected files and directories into a `.zip` archive;

![archiver.jpg](./public/changelog/assets/beta-3/archiver.jpg)

#### WSL Drives Detection

On Windows, the app now automatically detects installed WSL distributions and displays their drives in the navigator, allowing you to browse WSL file systems natively.

![wsl.jpg](./public/changelog/assets/beta-3/wsl.jpg)

#### Tag Editing

You can now edit tag names and colors. Open the tag selector on any file or directory to rename tags, change their color, or delete them.

![tag-editor.jpg](./public/changelog/assets/beta-3/tag-editor.jpg)

#### In-App Updates

You can now download and install updates directly from the update notification without leaving the app.

#### Copy Path

Added "Copy path" option to the file and directory context menu.

#### Close Duplicate Tabs

Added the ability to close duplicate tabs from the tab bar, removing all tabs that point to the same directory.

#### Home & Dashboard Context Menus

Items on the home page and dashboard now have full context menus, matching the functionality available in the navigator.

### New Settings

- **Show home media banner**: show or hide the home page media banner (`Settings > UI appearance > Home page media banner`);
- **Tooltip delay**: configure the delay before tooltips appear (`Settings > UI appearance > Tooltips`);
- **Relative time**: display recent timestamps in relative format, e.g. "5 min ago" (`Settings > General > Date / time`);
- **Date and time format**: configure month format, regional format, 12-hour clock, seconds, and milliseconds (`Settings > General > Date / time`);
- **Dialog backdrop blur**: set the blur intensity for dialog backdrops (`Settings > UI appearance > Style settings`);
- **Brightness and contrast filters**: adjust brightness and contrast style filters for the app UI (`Settings > UI appearance > Style settings`);
- **Overlay media brightness**: adjust brightness of the visual effects overlay media (`Settings > UI appearance > Visual effects`);
- **Visual Effects Mix Blend Mode**: adjust mix blend mode for visual effects, letting you choose how background media blends with the app UI (`Settings > UI appearance > Visual effects`);
- **Pause background video**: pause the home banner and background video when the app is idle or minimized (`Settings > UI appearance > Visual effects`);
- **Default file manager**: set Sigma File Manager as the default file explorer on Windows (`Settings > Experimental`);
- **Launch on system login**: automatically launch the app when you log into your system (`Settings > General > Startup behavior`);

### New Shortcuts

- **Copy current directory path** (`Ctrl+Shift+C`): copy the current directory path to clipboard;
- **Reload current directory** (`F5`): refresh the navigator file list;
- **Zoom in / out** (`Ctrl+=` / `Ctrl+-`): increase or decrease UI zoom;
- **Fullscreen** (`F11`): toggle full screen mode;

### New Languages

- **Hindi**;
- **Urdu**;

### UX Improvements

#### Quick View Enhancements

- **Media navigation**: navigate between files in the current directory without closing quick view;
- **Text file preview**: improved text file preview with proper encoding detection, inline editing, and parsed markdown rendering;

![quick-view.jpg](./public/changelog/assets/beta-3/quick-view.jpg)

#### Quick Search Enhancements

- **All properties**: search by any file property - name, size, item count, modified, created, accessed, path, or MIME type (e.g. `modified: today`, `mime: image`);
- **Size ranges**: filter by size using comparisons and ranges (e.g. `size: >=2mb`, `size: 1mb..10mb`);

![quick-search.jpg](./public/changelog/assets/beta-3/quick-search.jpg)

#### File Operations

- **Conflict resolution safety**: improved file safety within the conflict resolution modal to prevent accidental data loss;
- **Single-use paste**: copied items can only be pasted once, preventing accidental duplicate pastes;
- **Copy text**: allow copying UI text with `Ctrl+C` when no files are selected;

#### Visual Effects

- **Background manager**: added background manager to the settings page for centralized background customization;
- **Background effects reset**: added a reset button to background effects settings;

#### Other

- **App size reduction**: reduced app bundle size from 32 MB to 12 MB;
- **Global search**: display a "show settings" button in empty state and increased default search depth;
- **Windows shortcuts**: `.lnk` files now open their target in the navigator instead of launching externally;
- **Dashboard**: improved tagged section layout;
- **Address bar context menu**: added context menu to address bar items;
- **Navigator context menu**: show context menu when clicking empty area in the navigator;
- **Open in new tab**: open directories in a new tab with middle mouse click;
- **Tab scroll**: scroll newly added tabs into view automatically;
- **Menu focus**: menus no longer return focus to their trigger button when closed with a click outside;
- **Close search**: close global search with `Escape`;
- **Faster launch**: slightly improved app launch speed by preloading settings in Rust;
- **User directories**: added ability to add and remove user directories on the home page;
- **List limits**: decreased limits for frequent and history list entries to improve performance;

### UI Improvements

- **Toolbar icons**: unified toolbar icon colors across the app;
- **Card animations**: added stagger and fade-in effects to cards;
- **Light theme**: improved light theme colors and contrast;
- **Launch stability**: improved visual stability during app launch to reduce flickering;
- **Notifications**: improved notification design for better consistency;
- **Tab auto-scroll**: auto scroll the selected tab into view when opening the navigator page;
- **Root path labels**: normalized root path labels across tabs and info panel;
- **Translations**: improved translations across the app;

### Bug Fixes

- Fixed copying or moving many items freezing the UI; added file operation progress to the status center;
- Fixed deleting many items freezing the UI; added deletion progress to the status center;
- Fixed context menu in grid layout not opening for the current directory when another item already has a menu open;
- Fixed info panel not displaying all information for the current directory;
- Fixed app shortcuts being registered on the quick view window instead of only the main window;
- Fixed files dragged from web browsers not being handled;
- Fixed filenames from external URL drops not keeping valid segments;
- Fixed home banner being draggable;
- Fixed system icon cache not being keyed by file path, causing incorrect icons;
- Fixed inaccessible Windows root entries showing in the navigator;
- Fixed custom shortcuts being unidentified on some keyboard layouts;
- Fixed SSHFS connections on Linux;
- Fixed address bar creating duplicate history entries on breadcrumb click;
- Fixed global search results not responding to keyboard navigation;
- Fixed global search results not opening on click;
- Fixed global search status not syncing after incremental indexing;
- Fixed outbound file drag-and-drop not working in some applications;
- Fixed inconsistent shortcut badge design across the app;
- Fixed navigator column visibility in narrow panes;

---

## [2.0.0-beta.2] - February 2026

**Summary:** Global shortcuts, new settings, new features, improved file filtering, improved address bar, home banner improvements, and bug fixes.

### Global Shortcuts

You can now use keyboard shortcuts to interact with the app even when it's not in focus.

Added shortcuts:

- `Win+Shift+E` to show and focus the app window;

### New settings

Added setting to choose what happens when the last tab is closed.

![Setting close last tab](./public/changelog/assets/beta-2/setting-close-last-tab.png)

### New features

Added new early preview features:

- Network locations: allows you to connect a network location (SSHFS (SSH) / NFS / SMB / CIFS);
- [Linux] Drive mounting: allows you to unmount locations;

### File Filter

The file filter was improved:
- Now when you change directory, it clears and closes automatically;
- The "filter on type" feature activates in the selected pane, not the first one; 

### Address Bar

- Improved design and autocomplete logic;
- The path dividers are now dropdown menus that provide quick navigation to any parent directory;

![Divider menus](./public/changelog/assets/beta-2/divider-menus.png)

### Home Banner / Background effects

- Improved media banner editor design: 
  - Media banner options menu now opens to the bottom to avoid obscuring the view; 
  - You can now click outside to close the background position editor;
  - URL input moved above custom backgrounds; 
- Custom images/videos can be used in background visual effects;
- Removed some default media banner images;
- Added new banner image "Exile by Aleksey Hoffman";

### UX Improvements

- App restores previous window position on launch;
- The current tab can now be closed with shortcut `Ctrl+W` or middle mouse click;
- Increased file icon size in grid layout view;

### Bug Fixes

- Fixed moving files between tabs sometimes moving them to the wrong location;
- Fixed navigator sometimes showing wrong system icons for directories;
- Fixed multiple app and tray instances being created;
- Fixed shell extensions menu refetching data periodically which was forcing the list to scroll top all the time;

## [2.0.0-beta.1] - February 2026

**Summary:** Major usability and design improvements including keyboard navigation, new shortcuts, open in terminal, directory auto-refresh, drag and drop, and enhanced search and list views.

### Keyboard Navigation

Navigate files using the keyboard with full support for grid and list layouts and split view.

- Arrow keys for spatial navigation in grid view and sequential navigation in list view;
- Enter to open selected directory or file, Backspace to navigate back;
- Ctrl+Left / Ctrl+Right to switch focus between split view panes;
- Ctrl+T to open the current directory in a new tab;
- All navigation shortcuts are customizable in Settings > Shortcuts;

### Directory Auto-Refresh

The navigator view automatically refreshes when files are created, deleted, renamed, or modified in the current directory.

- File sizes update automatically when changed by external applications;
- Efficient file system watching with debouncing to avoid excessive refreshes;
- Smart diff-based updates only change affected items, preserving scroll position and selection;

### Drag and Drop

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/beta-1/drag-and-drop.mp4"></video>

You can now drag files and folders around to copy/move them with ease. Drag between panes, from or to search results lists, from or to external apps.

### Copy conflicts

Added modal window for easy copy/move conflict resolution.

### Auto Update

Added automatic checking for updates (can be controlled from settings).

### Home Banner Media Editor

Added editor for home page banner customization. You can now upload custom images and videos (both local and remote URL files are supported) 

### List View Enhancements

- Improved design and fixed little annoyances;
- Added column visibility customization: choose which columns to display;
- Added column sorting: click column headers to sort entries;
- Default navigator layout changed to list view;

### Global Search Improvements

- Updated layout and design with drag and drop support;
- Search is now available while drives are still being indexed;

### Open in Terminal

Open directories in your preferred terminal directly from the context menu.

- Automatic detection of installed terminals on Windows, macOS, and Linux;
- Windows Terminal shows all configured shell profiles with executable icons;
- Linux default terminal auto-detected and shown first;
- Includes normal and admin/elevated modes;
- Default shortcut: Alt+T;

### Localization

- Added Slovenian language (thanks to: @anderlli0053);

### UI / UX Improvements

- Added font selector: choose UI font from installed system fonts;
- Added "Create new" menu for quickly creating files or directories;
- Showing empty state view when navigating to empty directories;
- Status bar shows total items with hidden count when list is filtered;
- Newly created, copied, and moved items auto-scroll into view;
- Clipboard toolbar displayed once below panes instead of in each pane;
- Simplified rename modal design;
- Responsive toolbar icons that collapse into dropdown on small window sizes;
- Removed empty "Navigation" tab from settings;
- Renaming a directory now updates its path across all tabs, workspaces, favorites, tags, history, and frequent items;
- Deleting a file or directory now removes it from all stored lists and navigates affected tabs to home;
- Non-existent paths in favorites, tags, history, and frequent items are now auto-cleaned on startup;

### Bug Fixes

- Fixed global search indexing status not updating in real-time;
- Fixed split view pane not updating when its directory is deleted or renamed from the other pane;
- Fixed tabs loading with an error when their stored path no longer exists;
- Fixed system icons showing the same icon for all files of the same type instead of unique per-file icons;
- Fixed keyboard shortcuts not working in the second pane of split view;
- Fixed keyboard shortcuts stopping to work after page navigation;
- Fixed memory leak with filter keydown listeners not cleaned up on unmount;
- Linux: added support for default app retrieval in "open with" menu;

---

## [2.0.0-alpha.6] - January 2026

**Summary:** What's New window, Quick View, context menu enhancements, and new settings.

### What's New window

A changelog window that shows new features and improvements for each release.

- Automatically appears after updates (can be disabled);
- Browse through all releases;
- See detailed descriptions and screenshots for each feature;

### Quick View

Preview files without fully opening them using a lightweight preview window.

- Press `Space` or "Quick view" option in the context menu to quickly view files;
- Close instantly with `Space` or `Escape`.
- Supports images, videos, audio, text files, PDFs, and more;

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/alpha-6/quick-view.mp4"></video>

### Directory Size Calculation

- The size of directories is now auto calculated;
- You can see the total size of all directories, including all subdirectories and files, as soon as you open any directory;

![Open With](./public/changelog/assets/alpha-6/size.png)

### New Context Menu Options

#### Open With

- Choose which application to open a file with;
- Setup custom presets to open files in applications with flags;
- View all compatible applications for any file type;
- Set default applications for specific file types;

![Open With](./public/changelog/assets/alpha-6/open-with.png)

#### Shell Extensions

- Access Windows shell context menu items;
- Access third-party shell extensions (7-Zip, Git, etc.);

![Shell Extensions](./public/changelog/assets/alpha-6/shell-extensions.png)

### New Settings

#### Drive Detection

- Focuses the app when removable drives are connected (can be disabled);
- Control Windows Explorer auto-open behavior for removable drives;

#### Filter on Typing

Start typing anywhere in the navigator to instantly filter items in the current directory;

#### Settings Search Shortcut

New keyboard shortcut for quick access to settings search;

#### User Statistics Data

- Added statistics settings section;
- On dahsboard page you can see, navigate, clear history, favorites, and frequently used items;

### Search Improvements

Improved global search with a hybrid indexed + direct search system for more reliable and up-to-date results.

- Searches now consistently take less than 1 second (~1 TB fully filled drive), no matter where the files are on your drives; 
- When you search your "priority paths" (the ones that you open often), you get results instantly and it finds the files even if they were just created and weren't indexed yet.

#### Priority paths include: 
- User directories: Downloads, Documents, Desktop, Pictures, Videos, Music;
- Favorites;
- Recently opened;
- Frequently used;
- Tagged;

---

## [2.0.0-alpha.5] - January 2026

**Summary:** File operations, global search, and shortcut customization.

### Global Search

Powerful full-disk search that indexes and searches files across all your drives. Features fuzzy matching to find files even with typos, automatic periodic re-indexing, priority indexing for frequently used directories, and optional parallel scanning for faster indexing.

![Global Search](./public/changelog/assets/alpha-5/search.png)

### File Operations

Full file operation support with copy, move, and delete functionality including progress tracking. Also includes in-place file and folder renaming.

### Shortcut Editor

Customize all keyboard shortcuts in the app. View current bindings, detect conflicts, and reset to defaults.

### Navigator Enhancements

Added option to display native system icons for files and directories instead of minimalistic glyphs. Settings navigation tabs now stick to the page when scrolling.

---

## [2.0.0-alpha.4] - January 2026

**Summary:** Home page, visual effects, and user customization options.

### Home Page

A beautiful home page featuring an animated media banner, drive list, and quick access to common user directories like Documents, Downloads, Pictures, and more.

### Visual Effects

Customizable visual effects section in settings that adds blur, opacity, and noise effects to the app background. Supports different settings for each page.

### User Directories Editor

Customize your user directory cards with custom titles, icons, and paths. Personalize how your quick access directories appear on the home page.

### Banner Position Editor

Fine-tune the position of your home page banner backgrounds. Adjust zoom, horizontal and vertical positioning for the perfect look.

### Settings Improvements

- Settings search now works in any language, not just the current one;
- The app will restore the last visited settings tab on reload instead of opening the first one every time;

---

## [2.0.0-alpha.3] - December 2025

**Summary:** Navigator view with tabs, workspaces, and a new design system.

### Navigator View

The core file browsing experience with a modern tab system supporting workspaces, a new window toolbar design with integrated controls, and dual-pane navigation for efficient file management.

### Video Thumbnails

Added preview thumbnails for video files in the navigator.

### Design System Migration

Migrated the app from Vuetify to Sigma-UI for a more spacious, modern design with improved code quality.

---

## [2.0.0-alpha.1] - January 2024

**Summary:** Complete rewrite using modern technologies.

### Tauri Migration

Sigma File Manager v2 has been rebuilt from the ground up using Vue 3 Composition API, TypeScript, and Tauri v2. App installation size reduced from 153 MB to just 4 MB on Windows. Installed app size reduced from 419 MB to 12 MB.

### Resizable Panes

Added resizable panes feature which lets you split the navigator view in half and work with 2 directories side by side.

### Initial Features

Basic file navigation with directory listing, window management with minimize, maximize, and close controls, and an initial settings page structure.
