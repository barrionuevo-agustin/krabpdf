import { Check, Copy, X } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { textFor, type Locale } from '../../i18n';

interface CopyButtonProps {
  value: string;
  label: string;
  locale: Locale;
}

function copyWithSelection(value: string) {
  const previous = document.activeElement;
  const field = document.createElement('textarea');
  field.value = value;
  field.readOnly = true;
  field.style.cssText = 'position:fixed;inset:0 auto auto 0;opacity:0;pointer-events:none;font-size:16px';
  document.body.append(field);
  try {
    field.select();
    field.setSelectionRange(0, value.length);
    return document.execCommand('copy');
  } finally {
    field.remove();
    if (previous instanceof HTMLElement) previous.focus({ preventScroll: true });
  }
}

export default function CopyButton({ value, label, locale }: CopyButtonProps) {
  const text = textFor(locale);
  const [status, setStatus] = useState<'idle' | 'copied' | 'error'>('idle');
  const reset = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => () => {
    if (reset.current) clearTimeout(reset.current);
  }, []);

  async function copy() {
    let copied = false;
    try {
      if (navigator.clipboard) {
        await navigator.clipboard.writeText(value);
        copied = true;
      } else {
        // HTTP previews on a local network cannot use the Clipboard API.
        copied = copyWithSelection(value);
      }
    } catch {
      // The visible command remains selectable if clipboard access is unavailable.
    }
    if (reset.current) clearTimeout(reset.current);
    setStatus(copied ? 'copied' : 'error');
    reset.current = setTimeout(() => setStatus('idle'), 1800);
  }

  const Icon = status === 'copied' ? Check : status === 'error' ? X : Copy;
  const feedback = status === 'copied' ? text('Copiado', 'Copied') : status === 'error' ? text('Error al copiar', 'Copy failed') : '';

  return (
    <button className="press-button copy-button" type="button" onClick={copy} data-status={status} aria-label={label}>
      <span>{feedback || label}</span>
      <Icon size={14} strokeWidth={1.5} aria-hidden="true" />
      <span className="press-sr-only" role="status">{feedback}</span>
    </button>
  );
}
