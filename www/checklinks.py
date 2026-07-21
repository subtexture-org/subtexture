#!/usr/bin/env python3
"""Link checker for the docs site — run from the repo root.

Verifies (1) every path in www/nav.json exists on disk, and (2) every
relative .md link inside every nav-listed doc resolves. The site renders
the living corpus, so a broken path here is a broken page there — this is
the standing check behind the w3bl0rd/nug3 division of labor: nug3 edits
nav.json and the corpus indexes freely; this script is the flinch that
fires when a link points at nothing.

Usage:  python3 www/checklinks.py            # check nav + all nav-listed docs
        python3 www/checklinks.py <doc.md>…  # also check specific docs
Exit 1 on any failure, listing every offender.
"""
import json
import os
import re
import sys

MD_LINK = re.compile(r'\]\(([^)#\s]+\.md)\)')


def check_doc_links(doc):
    """Return the doc's relative .md links that do not resolve on disk."""
    try:
        text = open(doc, encoding='utf-8').read()
    except OSError as e:
        return [f'(unreadable: {e})']
    base = os.path.dirname(doc)
    bad = []
    for link in MD_LINK.findall(text):
        if re.match(r'https?://', link):
            continue
        target = os.path.normpath(os.path.join(base, link))
        if not os.path.exists(target):
            bad.append(link)
    return bad


def main():
    failures = []

    nav = json.load(open('www/nav.json', encoding='utf-8'))
    nav_paths = [item['path']
                 for section in nav['sections']
                 for item in section['items'] if 'path' in item]

    for p in nav_paths:
        if not os.path.exists(p):
            failures.append(f'nav.json → missing: {p}')

    docs = [p for p in nav_paths if os.path.exists(p)] + sys.argv[1:]
    for doc in docs:
        for link in check_doc_links(doc):
            failures.append(f'{doc} → broken link: {link}')

    if failures:
        print(f'FAIL ({len(failures)}):')
        for f in failures:
            print(' ', f)
        sys.exit(1)
    print(f'ok — {len(nav_paths)} nav paths, {len(docs)} docs checked, all links resolve')


if __name__ == '__main__':
    main()
