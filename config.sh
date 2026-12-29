#!/usr/bin/env bash
# Central configuration for the Umfa build.

DISTRO_NAME="Umfa"
DISTRO_ID="umfa"
DISTRO_VERSION="0.1"

# Where installed computers look for Umfa's updates, such as
# https://<account>.github.io/<public repository>, or our own domain. While this is
# empty, or there are no keys in packaging/keys/, the image gets no update source.
# The site must hold a signed index, even an empty one, before an image is built
# ("Publish update", init).
# It is written into every installed computer: choose it with care (docs/UPDATES.md)
UMFA_REPO_URL="${UMFA_REPO_URL:-https://midyadebangshu-spec.github.io/upd-pack_x0x0_uxfx}"
