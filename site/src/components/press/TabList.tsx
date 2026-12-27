import { useRef, type KeyboardEvent, type ReactNode } from 'react';

interface Tab<T extends string> {
  id: T;
  label: ReactNode;
}

interface TabListProps<T extends string> {
  tabs: readonly Tab<T>[];
  active: T;
  onChange: (id: T) => void;
  label: string;
  prefix: string;
  className: string;
  vertical?: boolean;
}

export default function TabList<T extends string>({ tabs, active, onChange, label, prefix, className, vertical }: TabListProps<T>) {
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);

  function move(event: KeyboardEvent<HTMLButtonElement>, index: number) {
    let target: number;
    switch (event.key) {
      case vertical ? 'ArrowUp' : 'ArrowLeft':
        target = (index - 1 + tabs.length) % tabs.length;
        break;
      case vertical ? 'ArrowDown' : 'ArrowRight':
        target = (index + 1) % tabs.length;
        break;
      case 'Home':
        target = 0;
        break;
      case 'End':
        target = tabs.length - 1;
        break;
      default:
        return;
    }

    event.preventDefault();
    onChange(tabs[target].id);
    buttons.current[target]?.focus();
  }

  return (
    <div className={className} role="tablist" aria-label={label} aria-orientation={vertical ? 'vertical' : undefined}>
      {tabs.map(({ id, label: tabLabel }, index) => (
        <button key={id} type="button" role="tab" ref={button => { buttons.current[index] = button; }}
          id={`${prefix}-tab-${id}`} aria-controls={`${prefix}-panel-${id}`} aria-selected={active === id}
          tabIndex={active === id ? 0 : -1} onClick={() => onChange(id)} onKeyDown={event => move(event, index)}>
          {tabLabel}
        </button>
      ))}
    </div>
  );
}
