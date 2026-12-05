Washi for Windows
=================

For Windows 10 and 11, x64. washi.exe is the whole app: copy it anywhere
and run it. It needs no Visual C++ Redistributable.

The file is not signed yet, so the first time SmartScreen says "Windows
protected your PC": click "More info", then "Run anyway".

Where Washi on a Mac uses Cmd, press Ctrl.

If the window does not appear or closes at once, run it from a command
prompt and send washi-log.txt:

    set RUST_BACKTRACE=1
    washi.exe 2> washi-log.txt

Settings and unsaved texts: %APPDATA%\dev.malikov.washi
