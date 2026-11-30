#!/bin/zsh
# Deploy a DRAFT agency site (a pack whose entries are not approved yet) as a demo preview, from COMMITTED files only.
#   scripts/deploy_agency_preview.sh <pack-dir> <pages-project> [branch]     e.g. packs/music-college reflexwork-music draft
# What makes it a preview, not a publication:
#   - only the preview branch is deployed (default "draft"); the project's production URL stays empty
#   - every page and file: not indexed (X-Robots-Tag + meta robots + robots.txt Disallow)
#   - every page shows a banner: draft from the public website, not approved by the agency
# DRY_RUN=<dir>: build and stamp into <dir>, deploy nothing (used by tests/agency_preview.test.mjs).
# Static: the build has no backend (no kernel, no LLM, no LINE), so nothing a visitor types leaves the browser.
set -e
pack=${1:?usage: deploy_agency_preview.sh <pack-dir> <pages-project> [branch]}
project=${2:?usage: deploy_agency_preview.sh <pack-dir> <pages-project> [branch]}
branch=${3:-draft}
[ "$branch" != "main" ] && [ "$branch" != "production" ] || { echo "ABORT: a draft is never deployed to the production branch"; exit 1; }
repo=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
rel=${pack#./}
[ -z "$(git -C "$repo" status --porcelain -- "$rel" submissions/ui scripts/new_agency.mjs)" ] \
  || { echo "ABORT: uncommitted changes in $rel, submissions/ui or scripts/new_agency.mjs - commit them first"; exit 1; }
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
git -C "$repo" archive HEAD "$rel" | tar -x -C "$tmp"
site="$tmp/site"
node "$repo/scripts/new_agency.mjs" "$tmp/$rel" "$site" --draft | tail -3
[ ! -e "$site.workers" ] || { echo "ABORT: worker configs in the build"; exit 1; }
name=$(node -e 'console.log(JSON.parse(require("fs").readFileSync(process.argv[1])).name)' "$tmp/$rel/agency.json")
banner="<div role=\"note\" style=\"background:#fff3cd;color:#664d03;border-bottom:1px solid #e0c97a;padding:8px 12px;font:14px/1.4 system-ui,sans-serif;text-align:center\">ฉบับร่างเพื่อสาธิต: ข้อมูลร่างจากเว็บไซต์สาธารณะของ${name} ยังไม่ได้รับการอนุมัติ ตรวจข้อมูลกับหน่วยงานก่อนใช้ · Draft demo, not approved by the agency</div>"
for f in "$site"/*.html; do
  if grep -q '<head>' "$f"; then perl -0pi -e 's/<head>/<head><meta name="robots" content="noindex, nofollow">/' "$f"
  else perl -0pi -e 's/^/<meta name="robots" content="noindex, nofollow">/' "$f"; fi
  B="$banner" perl -0pi -e 's/<body([^>]*)>/<body$1>$ENV{B}/' "$f"
done
printf 'User-agent: *\nDisallow: /\n' > "$site/robots.txt"
printf '/*\n  X-Robots-Tag: noindex, nofollow\n' > "$site/_headers"
if [ -n "$DRY_RUN" ]; then cp -R "$site" "$DRY_RUN"; echo "DRY_RUN: stamped site in $DRY_RUN, nothing deployed"; exit 0; fi
echo "DRAFT PREVIEW of $rel -> project $project, branch $branch ($(find "$site" -type f | wc -l | tr -d ' ') files from $(git -C "$repo" rev-parse --short HEAD))"
npx --yes wrangler@4 pages deploy "$site" --project-name="$project" --branch="$branch" \
  --commit-hash="$(git -C "$repo" rev-parse HEAD)" --commit-message="draft preview: $(git -C "$repo" log -1 --format=%s)"
