type Language = 'html' | 'css';

const htmlTokens = /(<!--[\s\S]*?-->|<\/?[\w:-]+(?:"[^"]*"|'[^']*'|[^'"<>])*?>)/g;
const tagTokens = /("[^"]*"|'[^']*'|^<\/?[\w:-]+|\/?>$)/g;
const cssTokens = /(\/\*[\s\S]*?\*\/|#[\da-fA-F]{3,8}\b|\b[\d.]+(?:px|mm|%)|[\w-]+(?=\s*:))/g;

function htmlMarkup(source: string) {
  return source.split(htmlTokens).map((token, index) => {
    if (token.startsWith('<!--')) return <span key={index} className="syntax-comment">{token}</span>;
    if (index % 2 === 0) return token;

    return <span key={index} className="syntax-attribute">{token.split(tagTokens).map((part, partIndex) => {
      if (part.startsWith('"') || part.startsWith("'")) return <span key={partIndex} className="syntax-string">{part}</span>;
      if (partIndex % 2 === 1) return <span key={partIndex} className="syntax-tag">{part}</span>;
      return part;
    })}</span>;
  });
}

interface SourceCodeProps {
  source: string;
  language: Language;
}

export default function SourceCode({ source, language }: SourceCodeProps) {
  return <>{language === 'html' ? htmlMarkup(source) : source.split(cssTokens).map((token, index) => {
    if (index % 2 === 0) return token;
    const tone = token.startsWith('/*') ? 'comment' : token.startsWith('#') || /^\d/.test(token) ? 'string' : 'attribute';
    return <span key={index} className={`syntax-${tone}`}>{token}</span>;
  })}</>;
}
