#!/usr/bin/env bash
# Central configuration for the Umfa build.

DISTRO_NAME="Umfa"
DISTRO_ID="umfa"
DISTRO_VERSION="0.1"

# Where installed computers look for Umfa's updates, such as
# https://<account>.github.io/<public repository>, or our own domain. While this is
# empty, or there are no keys in packaging/keys/, the image gets no update source.
# It is written into every installed computer: choose it with care (docs/UPDATES.md)
UMFA_REPO_URL="${UMFA_REPO_URL:-}"

# Fill these in from https://cdimage.ubuntu.com/kubuntu/releases/ (VERIFY the exact URL
# and take the SHA256 from the SHA256SUMS file next to the ISO).
BASE_ISO_URL="https://cdimage.ubuntu.com/kubuntu/releases/26.04.1/release/kubuntu-26.04.1-desktop-amd64.iso"
BASE_ISO_SHA256="831e4d4bb85098339ba43d3502cd6619b27e76daf37246a084cd68a6413090b8"
