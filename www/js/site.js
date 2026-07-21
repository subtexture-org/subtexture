// Subtexture docs site — corpus reader.
//
// The corpus (../docs, ../Pulse) is canonical; this site fetches the living
// markdown and renders it client-side. No build step, no copies. If www/
// ever moves out of the subtexture repo, CORPUS_BASE and SOURCE_BASE are
// the only location coupling.

const CORPUS_BASE = '../';
const SOURCE_BASE = 'https://github.com/repolex-ai/subtexture/blob/main/';

mermaid.initialize({ startOnLoad: false, theme: 'dark' });

const content = document.getElementById('content');
let navData = null;

// ── nav ─────────────────────────────────────────────────────────────

async function loadNav() {
    const r = await fetch('nav.json');
    navData = await r.json();
    const el = document.getElementById('nav-sections');
    navData.sections.forEach(sec => {
        const h = document.createElement('h3');
        h.textContent = sec.title;
        el.appendChild(h);
        const ul = document.createElement('ul');
        sec.items.forEach(item => {
            const li = document.createElement('li');
            const a = document.createElement('a');
            a.textContent = item.title;
            a.href = item.home ? '#/' : '#/doc/' + item.path;
            li.appendChild(a);
            ul.appendChild(li);
        });
        el.appendChild(ul);
    });
}

function markActive() {
    document.querySelectorAll('#nav-sections a').forEach(a => {
        a.classList.toggle('active', a.getAttribute('href') === location.hash ||
            (a.getAttribute('href') === '#/' && (location.hash === '' || location.hash === '#/')));
    });
}

// ── routing ─────────────────────────────────────────────────────────

function route() {
    const hash = location.hash;
    if (hash.startsWith('#/doc/')) {
        renderDoc(decodeURIComponent(hash.slice(6)));
    } else {
        renderHome();
    }
    markActive();
}

function renderHome() {
    content.innerHTML = '';
    content.appendChild(document.getElementById('home-template').content.cloneNode(true));
    content.scrollTop = 0;
}

// ── doc rendering ───────────────────────────────────────────────────

async function renderDoc(path) {
    content.innerHTML = '<div class="doc-loading">fetching ' + escapeText(path) + ' …</div>';
    let md;
    try {
        const r = await fetch(CORPUS_BASE + path);
        if (!r.ok) throw new Error('HTTP ' + r.status);
        md = await r.text();
    } catch (e) {
        content.innerHTML =
            '<div class="doc-error">could not fetch <code>' + escapeText(path) + '</code> (' +
            escapeText(e.message) + ') — it may have moved; the corpus is the authority: ' +
            '<a href="' + SOURCE_BASE + path + '">view on GitHub</a></div>';
        return;
    }

    const html = DOMPurify.sanitize(marked.parse(md));
    content.innerHTML =
        '<div class="doc-head"><code>' + escapeText(path) + '</code>' +
        '<a href="' + SOURCE_BASE + path + '">source</a></div>' +
        '<article class="doc-body">' + html + '</article>';
    content.scrollTop = 0;

    // Mermaid fences: marked emits <pre><code class="language-mermaid">.
    // Swap each for a <pre class="mermaid"> holding the raw text, then run.
    const fences = content.querySelectorAll('code.language-mermaid');
    fences.forEach(code => {
        const pre = document.createElement('pre');
        pre.className = 'mermaid';
        pre.textContent = code.textContent;
        code.closest('pre').replaceWith(pre);
    });
    if (fences.length) mermaid.run({ nodes: content.querySelectorAll('pre.mermaid') });

    // Relative .md links inside corpus docs stay inside the reader:
    // resolve against the current doc's directory and hash-route.
    const dir = path.substring(0, path.lastIndexOf('/') + 1);
    content.querySelectorAll('article a[href]').forEach(a => {
        const href = a.getAttribute('href');
        if (/^(https?:)?\/\//.test(href) || href.startsWith('#')) return;
        if (!/\.md(#.*)?$/i.test(href)) return;
        const resolved = new URL(href, 'https://x/' + dir).pathname.replace(/^\//, '');
        a.setAttribute('href', '#/doc/' + resolved);
    });
}

function escapeText(s) {
    const d = document.createElement('div');
    d.textContent = s;
    return d.innerHTML;
}

// ── boot ────────────────────────────────────────────────────────────

window.addEventListener('hashchange', route);
loadNav().then(route);
