#!/usr/bin/env bash
# Downloads, checks and builds OpenAL Soft for the 3D sound (the audio3d
# crate), while an image is built.
# Usage: openal.sh linux|windows PREFIX.
#
# The library only renders into the game's own mix, through its loopback
# device, so it's built with no sound backends. It's a shared library loaded at
# run time (it's LGPL, so a player can replace it), with its C++ runtime linked
# in, and with its default HRTF set built in.
set -euo pipefail

target=$1
prefix=$2
version=1.25.2
sha256=1dbaac44e7579d5bc8847ca8db4b2e8b9fd3961041f35ee20def4958301e1089

work=$(mktemp -d)
curl -fsSL -o "$work/openal.tar.bz2" "https://openal-soft.org/openal-releases/openal-soft-$version.tar.bz2"
echo "$sha256  $work/openal.tar.bz2" | sha256sum -c -
tar xjf "$work/openal.tar.bz2" -C "$work"
source=$work/openal-soft-$version

options=(-G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$prefix" -DCMAKE_INSTALL_LIBDIR=lib
    -DLIBTYPE=SHARED -DALSOFT_UTILS=OFF -DALSOFT_EXAMPLES=OFF -DALSOFT_NO_CONFIG_UTIL=ON
    -DALSOFT_INSTALL_CONFIG=OFF -DALSOFT_INSTALL_HRTF_DATA=OFF -DALSOFT_INSTALL_AMBDEC_PRESETS=OFF
    -DALSOFT_INSTALL_EXAMPLES=OFF -DALSOFT_INSTALL_UTILS=OFF -DALSOFT_UPDATE_BUILD_VERSION=OFF
    -DALSOFT_ENABLE_MODULES=OFF -DALSOFT_EAX=OFF -DALSOFT_RTKIT=OFF
    -DALSOFT_STATIC_STDCXX=ON)
for backend in PIPEWIRE PULSEAUDIO ALSA OSS SOLARIS SNDIO WASAPI DSOUND WINMM JACK PORTAUDIO WAVE SDL2 SDL3 COREAUDIO OBOE OPENSL; do
    options+=("-DALSOFT_BACKEND_$backend=OFF")
done
case $target in
    linux)
        # The library must not need a newer glibc than the game's program
        # (2.34), or 3D sound is gone on such a system. So the system's own
        # libgcc is used, and the arc4random that the C++ runtime linked in
        # asks of glibc 2.36 is answered here.
        cat >"$work/arc4random.c" <<'EOF'
#include <stdint.h>
#include <stdlib.h>
#include <sys/random.h>
uint32_t arc4random(void)
{
    uint32_t value;
    if (getrandom(&value, sizeof value, 0) != sizeof value)
        abort();
    return value;
}
EOF
        cc -c -O2 -fPIC -fvisibility=hidden "$work/arc4random.c" -o "$work/arc4random.o"
        options+=(-DCMAKE_SHARED_LINKER_FLAGS="$work/arc4random.o")
        ;;
    windows)
        # The "posix" compilers: the others have no C++ threads.
        options+=(-DCMAKE_SYSTEM_NAME=Windows -DCMAKE_C_COMPILER=x86_64-w64-mingw32-gcc-posix
            -DCMAKE_CXX_COMPILER=x86_64-w64-mingw32-g++-posix -DCMAKE_RC_COMPILER=x86_64-w64-mingw32-windres
            -DALSOFT_STATIC_LIBGCC=ON -DALSOFT_STATIC_WINPTHREAD=ON -DALSOFT_BUILD_IMPORT_LIB=OFF)
        ;;
    *)
        echo "openal.sh: linux or windows, not $target" >&2
        exit 1
        ;;
esac

cmake -S "$source" -B "$work/build" "${options[@]}"
cmake --build "$work/build"
cmake --install "$work/build"

licences=$prefix/share/licenses/openal-soft
mkdir -p "$licences"
cp "$source/COPYING" "$source/BSD-3Clause" "$source/LICENSE-pffft" "$licences/"
cp "$source/fmt-11.2.0/LICENSE" "$licences/LICENSE-fmt"
cp "$source/gsl/LICENSE" "$licences/LICENSE-gsl"
cat >"$licences/NOTICE.txt" <<EOF
OpenAL Soft $version, https://openal-soft.org/

The 3D sound, the reverb and the sound for headphones are made by OpenAL Soft,
which comes with this program as a library of its own: OpenAL32.dll on Windows,
usr/lib/libopenal.so.1 inside the AppImage.

Licence: the GNU Library General Public License, version 2 or later (COPYING).
Parts of it are under other licences: BSD-3Clause, LICENSE-pffft, LICENSE-fmt
and LICENSE-gsl.

Source: the release this program comes from also holds
openal-soft-$version.tar.bz2, the unchanged source of this library. It's also at
https://openal-soft.org/openal-releases/openal-soft-$version.tar.bz2
build/openal.sh in the program's source repository builds it, with the options
used here.

Your own build of the library works too: replace OpenAL32.dll on Windows; on
Linux unpack the AppImage (--appimage-extract), replace usr/lib/libopenal.so.1
and start AppRun.

Headphone sound: the HRTF data built into OpenAL Soft is based on the KEMAR
measurements of Bill Gardner and Keith Martin, MIT Media Lab
(https://sound.media.mit.edu/resources/KEMAR.html):
"This data is Copyright 1994 by the MIT Media Laboratory. It is provided free
with no restrictions on use, provided the authors are cited when the data is
used in any research or commercial application."
EOF
# The release hands out the source with the binaries (build.sh).
mkdir -p "$prefix/share/openal-soft-source"
cp "$work/openal.tar.bz2" "$prefix/share/openal-soft-source/openal-soft-$version.tar.bz2"
rm -rf "$work"
