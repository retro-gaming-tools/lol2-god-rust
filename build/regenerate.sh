#!/usr/bin/env bash
# Runs inside the image from build/Dockerfile; see ../regenerate.sh.
set -euo pipefail

config=/src/recomp.json
setting() { jq -r "$1" "$config"; }

# The recompiler builds against the runtime beside it, as in the tool.
mkdir -p /recomp /generated /out
cp -r /src/recompiler/. /recomp/
cp -r /src/runtime /recomp/runtime
ln -s /src /port
cp -r /src/mods /generated/mods
[[ -d /src/release ]] && cp -r /src/release /generated/release

export CARGO_HOME=/opt/cargo
echo "== building the recompiler"
cargo fetch --quiet --locked --manifest-path /recomp/Cargo.toml
cargo build --quiet --release --offline --locked --manifest-path /recomp/Cargo.toml --target-dir /out/target

# A game with several programs keeps one crate for each in programs/. Its files
# are found by SHA-256 in the folders the player gave (/games/0, /games/1, ...),
# whatever they're called there: recompFiles names a file as `XA.EXE@de`, where
# the tag only tells versions of one program apart. A file that isn't found is
# passed as `NAME|-=SHA256`, which the recompiler only names (see its main.rs).
files=()
missing=()
found=0

# Sets `path` to the file of that name (a recompFiles key, without its folder
# and tag) and SHA-256 in the given folders, or to nothing.
find_by_checksum() {
    local key=$1 sha=$2 candidate wanted
    shift 2
    wanted=${key%@*}
    wanted=${wanted##*/}
    path=
    while IFS= read -r -d '' candidate; do
        if [[ $(sha256sum "$candidate" | cut -d' ' -f1) == "$sha" ]]; then
            path=$candidate
            break
        fi
    done < <(find "$@" -type f -iname "$wanted" -print0 2>/dev/null)
}

# In a repo without programs/, a file named `RERES.dll@de` is another version
# of one listed before it, with the same code and other data. It isn't
# translated: src/main.rs only accepts its checksum too. `accepted` is what
# belongs there for each file, `seen` what the recompiler can confirm from the
# files the player has.
declare -A accepted=() seen=()
other_versions=()
if [[ -d /src/programs ]]; then
    # An archive named in recompArchives (a game's installer archive, such as
    # Z.PAC) may hold a program: the recompiler unpacks each one it is given
    # (`recomp --unpack ARCHIVE FOLDER`), and the search covers what's inside.
    roots=(/games)
    declare -A archive_of=()
    archives=0
    while IFS= read -r archive_name; do
        while IFS= read -r -d '' archive; do
            archives=$((archives + 1))
            mkdir -p "/unpacked/$archives"
            echo "== unpacking ${archive#/games/*/}"
            if /out/target/release/recomp --unpack "$archive" "/unpacked/$archives"; then
                roots+=("/unpacked/$archives")
                archive_of[$archives]=${archive#/games/*/}
            fi
        done < <(find /games -type f -iname "$archive_name" -print0 2>/dev/null)
    done < <(jq -r '.recompArchives // [] | .[]' "$config")
    echo "== looking for the game's programs by checksum"
    while IFS=$'\t' read -r key sha label; do
        find_by_checksum "$key" "$sha" "${roots[@]}"
        if [[ -n $path ]]; then
            if [[ $path == /unpacked/* ]]; then
                number=${path#/unpacked/}
                number=${number%%/*}
                echo "  $key: ${path#/unpacked/$number/} (in ${archive_of[$number]})"
            else
                echo "  $key: ${path#/games/*/}"
            fi
            files+=("$key|$path=$sha")
            found=$((found + 1))
        else
            echo "  $key: not found ($label)"
            files+=("$key|-=$sha")
            missing+=("$key ($label)")
        fi
    done < <(jq -r '(.recompVersionNames // {}) as $names | .recompFiles // {} | to_entries[] | "\(.key)\t\(.value)\t\($names[.key] // .key)"' "$config")
    if [[ $found -eq 0 ]]; then
        echo "None of the game's programs is in the folders you gave, so there is nothing to check." >&2
        echo "The programs this release was made for:" >&2
        printf '  %s\n' "${missing[@]}" >&2
        exit 2
    fi
else
    while IFS=$'\t' read -r key sha; do
        if [[ ${key##*/} != *@* ]]; then
            files+=("/game/$key=$sha")
            accepted[$key]=$sha
            seen[$key]=$sha
            continue
        fi
        base=${key%@*}
        accepted[$base]+=" $sha"
        find_by_checksum "$key" "$sha" /games
        if [[ -n $path ]]; then
            files+=("$key|$path=$sha")
            seen[$base]+=" $sha"
        else
            other_versions+=("$key")
        fi
    done < <(setting '.recompFiles // {} | to_entries[] | "\(.key)\t\(.value)"')
fi

export RECOMP_VERSION RECOMP_REPO RECOMP_PATCHES RECOMP_SWITCHES RECOMP_RENDERERS RECOMP_LANGUAGES RECOMP_MUSIC RECOMP_REGISTRY RECOMP_CD RECOMP_INSTALL RECOMP_CD_TRACKS RECOMP_VERSION_NAMES RECOMP_THEME RECOMP_NORMAL_EXITS RECOMP_TRANSLATOR
RECOMP_TRANSLATOR=$(setting '.recompTranslator // {} | to_entries | map("\(.key)=\(.value)") | join(";")')
RECOMP_THEME=$(setting '.launcherTheme // {} | to_entries | map("\(.key)=\(.value)") | join(";")')
RECOMP_VERSION_NAMES=$(setting '.recompVersionNames // {} | to_entries | map("\(.key)=\(.value)") | join(";")')
RECOMP_REGISTRY=$(setting '.recompRegistry // [] | join(";")')
RECOMP_CD=$(setting '.recompCd // ""')
RECOMP_INSTALL=$(setting '.recompInstall // [] | join(";")')
RECOMP_CD_TRACKS=$(setting '.recompCdTracks // [] | join(" ")')
RECOMP_NORMAL_EXITS=$(setting '.recompNormalExits // [] | map(tostring) | join(" ")')
RECOMP_VERSION=$(setting '.recompVersion // ""')
RECOMP_REPO=$(setting '.recompRepo // ""')
RECOMP_PATCHES=$(setting '.recompPatches // [] | join(";")')
RECOMP_SWITCHES=$(setting '.recompSwitches // {} | to_entries | map("\(.key)=\(.value)") | join(";")')
RECOMP_RENDERERS=$(setting '.recompRenderers // [] | join(";")')
RECOMP_LANGUAGES=$(setting '.recompLanguages // [] | join(";")')
RECOMP_MUSIC=$(setting '.recompMusic // [] | join(";")')

echo "== recompiling your copy of the game"
/out/target/release/recomp "$(setting .name)" "$(setting '.title // .name')" \
    "$(setting '.needs // "your own copy of the game"')" "$(setting '.recompCommand // "game.exe"')" \
    "${files[@]}"

# The checksums of the other versions the player doesn't have come from
# recomp.json, so that all the rest of src/main.rs can still be compared.
for base in "${!accepted[@]}"; do
    if [[ -n ${seen[$base]:-} && ${accepted[$base]} != "${seen[$base]}" ]]; then
        sed -i "s/sha256: \"${seen[$base]}\"/sha256: \"${accepted[$base]}\"/" /generated/src/main.rs
    fi
done

echo "== comparing with this repository"
status=0
for path in src runtime Cargo.toml build.rs VERSION README.md icon.rc .gitignore; do
    if ! diff -r -q "/generated/$path" "/src/$path"; then
        status=1
    fi
done

# Each program that was translated is compared on its own. The ones that were
# only named are not checked, and a folder here that no program of the game
# goes with is a difference too.
if [[ -d /src/programs ]]; then
    checked=0
    while read -r slug state; do
        if [[ $state == present ]]; then
            checked=$((checked + 1))
            if ! diff -r -q "/generated/programs/$slug" "/src/programs/$slug"; then
                status=1
            fi
        fi
    done < /out/programs.txt
    for folder in /src/programs/*/; do
        slug=$(basename "$folder")
        if ! grep -q "^$slug " /out/programs.txt; then
            echo "programs/$slug is in this repository, but no program of the game makes it"
            status=1
        fi
    done
    echo "Checked $checked of $(wc -l < /out/programs.txt) programs."
    if [[ ${#missing[@]} -gt 0 ]]; then
        echo "Not checked, because they weren't in the folders you gave:"
        printf '  %s\n' "${missing[@]}"
    fi
fi

if [[ ${#other_versions[@]} -gt 0 ]]; then
    echo "This release also takes these files from other versions of the game. They have the same code,"
    echo "and they weren't in the folders you gave, so their checksums weren't checked:"
    printf '  %s\n' "${other_versions[@]}"
fi

if [[ $status -eq 0 ]]; then
    if [[ ${#missing[@]} -gt 0 ]]; then
        echo "No differences in what was checked: the code of the programs you have is exactly what the recompiler makes from them."
    else
        echo "No differences: the code here is exactly what the recompiler makes from your game."
    fi
else
    echo "The files above differ from what the recompiler makes from your game."
fi
exit $status
