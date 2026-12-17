import { Button, Icon } from '@pero/app-sdk/ui';
import { keyId, type Endpoint, type Knowledge, type ObjectKey, type Translate } from './ontology';
import { IdentityBadge, TypeGlyph } from './status';

export function catalogEntries(knowledge: Knowledge): Endpoint[] {
  const entries = new Map<string, Endpoint>();
  for (const object of knowledge.objects) {
    const key = {kind: 'object', id: object.id} as const;
    entries.set(keyId(key), {key, label: object.label, conceptType: object.conceptType, status: 'verified'});
  }
  for (const {subject, object} of knowledge.assertions) {
    for (const end of [subject, object]) {
      if (!entries.has(keyId(end.key))) entries.set(keyId(end.key), end);
    }
  }
  return [...entries.values()].sort((a, b) => a.label.localeCompare(b.label)
    || Number(b.key.kind === 'object') - Number(a.key.kind === 'object'));
}

export function ObjectCatalog({entries, current, search, onSearch, open, t}: {
  entries: Endpoint[]; current: ObjectKey | null; search: string; onSearch: (value: string) => void;
  open: (key: ObjectKey) => void; t: Translate;
}) {
  const query = search.trim().toLocaleLowerCase();
  const shown = entries.filter(({key, label, conceptType}) =>
    [label, t(conceptType), key.kind === 'object' ? key.id : ''].some(value => value.toLocaleLowerCase().includes(query)));
  return <aside className="ontology-catalog" aria-label={t('objects')}>
    <label className="ontology-catalog-search">
      <Icon name="search" size={16}/>
      <input type="search" aria-label={t('searchObjects')} placeholder={t('searchObjects')} value={search}
        onChange={event => onSearch(event.target.value)}/>
    </label>
    {shown.length ? <ul className="ontology-catalog-list">
      {shown.map(({key, label, conceptType, status}) => <li key={keyId(key)}>
        <Button variant="ghost" className="ontology-catalog-row" title={key.kind === 'object' ? key.id : t(status)}
          aria-current={current && keyId(current) === keyId(key) ? 'true' : undefined} onClick={() => open(key)}>
          <TypeGlyph kind={conceptType}/><span className="ontology-catalog-name">{label}</span><IdentityBadge status={status} t={t}/>
        </Button>
      </li>)}
    </ul> : <p className="ontology-quiet" role="status">{t(query ? 'noMatchingObjects' : 'noProjectObjects')}</p>}
  </aside>;
}
