@echo off
rem Yodie Land: local Windows build. Double-click or run from any prompt.
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul || exit /b 1
rem LLVM goes last: it is only for libclang, the C/C++ compiler stays MSVC.
set "PATH=%PATH%;%LOCALAPPDATA%\Microsoft\WinGet\Links;C:\Program Files\LLVM\bin"
set CC=cl
set CXX=cl
set "LIBCLANG_PATH=C:\Program Files\LLVM\bin"
set "VCPKG_ROOT=C:\vcpkg"
set "VCPKG_INSTALLATION_ROOT=C:\vcpkg"
set CMAKE_GENERATOR=Ninja
cd /d "%~dp0"
rem Extra arguments go to cargo, e.g. "build-local.cmd --lib".
cargo build --release %* || exit /b 1
copy /y packaging\spotifast-portable.txt target\release\ >nul
copy /y assets\yodie\CREDITS.md target\release\yodie-credits.md >nul
echo Built: %~dp0target\release\spotifast.exe
