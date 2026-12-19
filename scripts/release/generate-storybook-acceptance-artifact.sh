#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$script_dir/storybook-acceptance-setup.sh"
source "$script_dir/storybook-acceptance-validators.sh"
source "$script_dir/storybook-acceptance-generate.sh"
source "$script_dir/storybook-acceptance-crops.sh"
source "$script_dir/storybook-acceptance-manifest.sh"
