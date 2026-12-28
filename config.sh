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
