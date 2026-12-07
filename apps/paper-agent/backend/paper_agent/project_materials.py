"""Read a public GitHub README and its directly cited research sources."""
import base64
import binascii
import json
import re
import time
from urllib.parse import urlsplit

from .model import Invalid
from .resource_fetch import PublicMetadata
from .resource_inspection import ResearchPage


def github_materials(request, fetch=None):
    if not isinstance(request, dict) or set(request) != {'url'}:
        raise Invalid('Supply one public GitHub repository URL')
    url = request['url']
    match = re.fullmatch(r'https://github\.com/([A-Za-z0-9_.-]+)/([A-Za-z0-9_.-]+)/?', url) if isinstance(url, str) else None
    if not match or any(part in ('.', '..') for part in match.groups()) or len(url) > 240:
        raise Invalid('Supply one public GitHub repository URL')
    repo = '/'.join(match.groups())
    api = 'https://api.github.com/repos/' + repo
    fetch = fetch or PublicMetadata().fetch
    deadline = time.monotonic() + 24

    def read(link):
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise Invalid('Project source reading reached its time limit')
        return fetch(link, timeout=min(8, remaining))

    metadata = json.loads(read(api).text)
    if metadata.get('private') is not False or str(metadata.get('full_name', '')).lower() != repo.lower():
        raise Invalid('The public repository identity could not be confirmed')
    commit = json.loads(read(api + '/commits/HEAD').text).get('sha')
    if not isinstance(commit, str) or not re.fullmatch(r'[a-f0-9]{40}', commit):
        raise Invalid('GitHub did not return a fixed commit')
    readme = json.loads(read(api + '/readme?ref=' + commit).text)
    try:
        if readme['encoding'] != 'base64':
            raise ValueError()
        markdown = base64.b64decode(readme['content']).decode()
    except (KeyError, TypeError, ValueError, binascii.Error) as error:
        raise Invalid('GitHub did not return a readable README at the selected commit') from error
    permalink = readme.get('html_url', '')
    if not isinstance(permalink, str) or not permalink.startswith(f'https://github.com/{metadata["full_name"]}/blob/{commit}/'):
        raise Invalid('README is not bound to the selected repository and commit')

    def capture(kind, address, title, text, revision=None, cited_by=None):
        text = ''.join(c for c in text if c in '\t\n\r' or c.isprintable()).strip()
        bounded = text.encode()[:10500].decode(errors='ignore')
        if not bounded:
            raise Invalid('The source did not return readable text')
        return dict(kind=kind, url=address, title=title, text=bounded,
                    truncated=bounded != text, revision=revision, cited_by=cited_by)

    materials = [capture('github', permalink, metadata['full_name'], markdown, commit)]
    links = [url.rstrip('.,') for url in re.findall(r'https://[^\s<>"\])}]+', markdown)]
    paper = next((link for link in links if re.match(r'https://(?:doi\.org/10\.\d+/|arxiv\.org/abs/)', link)), None)
    homepage = metadata.get('homepage')
    web = next((link for link in links if (urlsplit(link).hostname or '').startswith('docs.')), None)
    web = web or (homepage if isinstance(homepage, str) and homepage.startswith('https://') else None)
    gaps = []
    for kind, link in [('paper', paper), ('web', web)]:
        if not link:
            gaps.append(f'No {kind} link was identified in the repository')
            continue
        try:
            document = read(link)
            if document.content_type not in ('text/html', 'application/xhtml+xml'):
                raise Invalid('Only an HTML reading was authorized')
            page = ResearchPage(document.url)
            page.feed(document.text)
            page.close()
            title = page.first('citation_title', 'og:title') or page.title.strip() or document.url
            revision = link if kind == 'paper' else None
            material = capture(kind, document.url, title, '\n'.join(page.body), revision, link)
            if sum(map(len, page.body)) >= 16000:
                material['truncated'] = True
            materials.append(material)
        except Invalid as error:
            gaps.append(f'{kind}: {link} — {error.detail}')
    return dict(materials=materials, gaps=gaps)
