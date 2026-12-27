## Which file do I need?

| System | Desktop application | Command line |
|---|---|---|
| Windows | `windows-x86_64.zip` | in the same file |
| macOS 11 or newer | `macos-universal.dmg` | `cli-…-macos-universal.tar.gz` |
| Linux, most PCs | `linux-x86_64.AppImage` | `cli-…-linux-x86_64.tar.gz` |
| Linux on ARM | `linux-aarch64.AppImage` | `cli-…-linux-aarch64.tar.gz` |

**Windows:** unpack the file and start `wordportrait-gui.exe`. If Windows warns about an
unknown publisher, choose "More info" and "Run anyway".

**macOS:** this version has not been tried on a real Mac yet, so please report problems.
Drag the application into the Applications folder and open it. macOS blocks it at
first, because it is not registered with Apple. To allow it, go to System Settings →
Privacy & Security and choose "Open Anyway".

**Linux:** allow the AppImage to run with `chmod +x`, then start it. It needs glibc 2.35
or newer, for example Ubuntu 22.04, Debian 12 or Fedora 36.
