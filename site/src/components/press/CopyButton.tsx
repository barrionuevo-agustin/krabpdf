import { Check, Copy, Terminal, X } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { textFor, type Locale } from '../../i18n';

interface CopyButtonProps {
  value: string;
  label: string;
  variant?: 'command';
  locale: Locale;
}

export default function CopyButton({ value, label, variant, locale }: CopyButtonProps) {
  const text = textFor(locale);
  const [status, setStatus] = useState<'idle' | 'copied' | 'error'>('idle');
  const reset = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => () => {
    if (reset.current) clearTimeout(reset.current);
  }, []);

  async function copy() {
    if (reset.current) clearTimeout(reset.current);

    try {
      await navigator.clipboard.writeText(value);
      setStatus('copied');
    } catch {
      setStatus('error');
    }

    reset.current = setTimeout(() => setStatus('idle'), 1800);
  }

  const Icon = status === 'copied' ? Check : status === 'error' ? X : Copy;
  const feedback = status === 'copied' ? text('Copiado', 'Copied') : status === 'error' ? text('Error al copiar', 'Copy failed') : '';

  return (
    <button className={`press-button copy-button${variant ? ' copy-command' : ''}`} type="button" onClick={copy} data-status={status} aria-label={variant ? text(`Copiar ${label}`, `Copy ${label}`) : label}>
      {variant && <Terminal size={14} strokeWidth={1.5} aria-hidden="true" />}
      <span>{feedback || label}</span>
      <Icon size={14} strokeWidth={1.5} aria-hidden="true" />
      <span className="press-sr-only" role="status">{feedback}</span>
    </button>
  );
}
