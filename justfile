mod cli
mod gui
mod i18n
mod i18n-macros
mod lib
mod lib-macros
mod lib-has

build-output-dir := "build-output"

[default]
[doc("List available recipes")]
list:
    @just --list

[doc("Run a fully optimized release build")]
[group("build")]
build-gui features='': create-build-output-dir
    just gui::build release '{{ features }}'
    rm -f '{{ build-output-dir }}/openscq30-gui'
    cp target/release/openscq30-gui '{{ build-output-dir }}/'

[doc("Run a release build with excessively slow optimizations disabled")]
[group("build")]
build-gui-fast features='': create-build-output-dir
    just gui::build release-fast '{{ features }}'
    rm -f '{{ build-output-dir }}/openscq30-gui'
    cp target/release-fast/openscq30-gui '{{ build-output-dir }}/'

[doc("Build the windows installer. The gui must be built first.")]
[group("build")]
[windows]
build-gui-installer: create-build-output-dir
    ./packaging/windows/build.sh
    cp packaging/windows/Output/Ma-Soundcore-Headphones-Controller-Setup-*.exe '{{ build-output-dir }}/'

[doc("Run a fully optimized release build")]
[group("build")]
build-cli features='': create-build-output-dir
    just cli::build release '{{ features }}'
    rm -f '{{ build-output-dir }}/openscq30'
    cp target/release/openscq30 '{{ build-output-dir }}/'

[doc("Run a release build with excessively slow optimizations disabled")]
[group("build")]
build-cli-fast features='': create-build-output-dir
    just cli::build release-fast '{{ features }}'
    rm -f '{{ build-output-dir }}/openscq30'
    cp target/release-fast/openscq30 '{{ build-output-dir }}/'

[group("build")]
[private]
create-build-output-dir:
    mkdir -p build-output

[doc("Run all tests")]
test: lib::test cli::test gui::test

test-cov: lib::test-cov cli::test-cov gui::test-cov

llvm-cov-clean:
    cargo llvm-cov clean --workspace

[arg("format", pattern="lcov|html")]
[script("bash")]
test-cov-report format='lcov':
    set -euo pipefail

    case '{{ format }}' in
        lcov)
            format_args="--lcov --output-path lcov.info"
            ;;
        html)
            format_args="--html"
            ;;
        *)
            echo Invalid format
            exit 1
            ;;
    esac

    cargo llvm-cov report $format_args

alias fmt := format

[parallel]
format: cli::format gui::format i18n::format i18n-macros::format lib::format lib-macros::format lib-has::format format-docs

[private]
[script("bash")]
format-docs:
    set -euo pipefail
    if command -v prettier > /dev/null; then
        prettier --write README.md CHANGELOG.md docs/*.md tools/soundcore-device-faker/README.md
    else
        echo "Prettier not installed, skipping markdown formatting"
    fi

[parallel]
format-check: cli::format-check gui::format-check i18n::format-check i18n-macros::format-check lib::format-check lib-macros::format-check lib-has::format-check format-check-docs

[private]
[script("bash")]
format-check-docs:
    set -euo pipefail
    if command -v prettier > /dev/null; then
        prettier --check README.md CHANGELOG.md docs/*.md tools/soundcore-device-faker/README.md
    else
        echo "Prettier not installed, skipping markdown format check"
    fi

[script("bash")]
shellcheck:
    set -euxo pipefail

    if command -v fdfind >/dev/null; then
        fd_command=fdfind
    else
        fd_command=fd
    fi
    $fd_command --type file --extension sh --exec shellcheck {}
