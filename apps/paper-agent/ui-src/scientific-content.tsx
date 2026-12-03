import React from 'react';
import { Table, Button } from '@pero/app-sdk/ui';
import { Equation } from '@pero/app-sdk/pages';
import Markdown, { defaultUrlTransform } from 'react-markdown';
import remarkGfm from 'remark-gfm';
import remarkMath from 'remark-math';
import rehypeHighlight from 'rehype-highlight';
import type { Evidence } from './types';

/** Source text remains immutable; references resolve only against this section's evidence. */
export function ScientificContent({ content, evidence = [], onCite, citationLabel = 'Evidence' }: {
  content: string; evidence?: Evidence[]; onCite?(value: Evidence): void; citationLabel?: string;
}) {
  return <div className="pa-scientific"><Markdown remarkPlugins={[remarkGfm, remarkMath]}
    rehypePlugins={[[rehypeHighlight, { detect: false, plainText: ['math'] }]]}
    urlTransform={url => /^evidence:[1-9]\d*$/.test(url) ? url : defaultUrlTransform(url)}
    components={{
      a({ href, children }) {
        const match = /^evidence:([1-9]\d*)$/.exec(href ?? '');
        if (match) {
          const ref = evidence[Number(match[1]) - 1];
          return ref && onCite ? <Button variant="link" type="button" className="pa-inline-citation" aria-label={`${citationLabel} ${match[1]}`} onClick={() => onCite(ref)}>{children}<sup>{match[1]}</sup></Button> : <span>{children} [?]</span>;
        }
        return <a href={href} target={href?.startsWith('#') ? undefined : '_blank'} rel="noreferrer">{children}</a>;
      },
      code({ node: _node, className, children, ...props }) {
        if (className?.split(' ').includes('math-inline') && typeof children === 'string')
          return <Equation latex={children} inline/>;
        return <code {...props} className={className}>{children}</code>;
      },
      pre({ node, children, ...props }) {
        const code = node?.children[0];
        if (code?.type === 'element' && code.tagName === 'code' &&
            Array.isArray(code.properties.className) && code.properties.className.includes('language-math')) {
          const source = code.children[0];
          if (source?.type === 'text') return <Equation latex={source.value.trimEnd()}/>;
        }
        return <pre {...props}>{children}</pre>;
      },
      table: ({ children }) => <Table label="Scientific table" className="pa-table-scroll">{children}</Table>,
      img: ({ src, alt }) => src ? <img src={src} alt={alt ?? ""} loading="lazy" referrerPolicy="no-referrer"/> : <span>{alt}</span>,
    }}>{content}</Markdown></div>;
}
