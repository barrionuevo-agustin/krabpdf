import { Braces, FileText, Layers, LayoutGrid, Pause, Play } from 'lucide-react';
import { gsap } from 'gsap';
import { useEffect, useRef, useState } from 'react';
import { textFor, type Locale } from '../../i18n';
import PressLineArt from './PressLineArt';

const frames = ['input+=.53', 'layout+=.53', 'pages+=.77', 'output+=1.02'];

interface PressControl {
  refresh: () => void;
  inspect: (index: number) => void;
}

export default function PressLine({ locale }: { locale: Locale }) {
  const text = textFor(locale);
  const scene = useRef<HTMLElement>(null);
  const control = useRef<PressControl>(null);
  const wantsPlayback = useRef(true);
  const [motion, setMotion] = useState(false);
  const [paused, setPaused] = useState(false);
  const [stage, setStage] = useState(0);
  const stages = [
    { key: 'source', Icon: Braces, name: 'HTML + CSS', detail: text('Carga la estructura y los estilos.', 'Load the structure and styles.') },
    { key: 'layout', Icon: LayoutGrid, name: text('Composición', 'Layout'), detail: text('Calcula la posición de texto y gráficos.', 'Position the text and graphics.') },
    { key: 'pages', Icon: Layers, name: text('Paginación', 'Pagination'), detail: text('Distribuye el contenido en hojas.', 'Flow the content across pages.') },
    { key: 'pdf', Icon: FileText, name: 'PDF', detail: text('Entrega el documento vectorial.', 'Deliver the vector document.') },
  ];

  useEffect(() => {
    const figure = scene.current;
    if (!figure) return;
    const media = gsap.matchMedia(figure);
    media.add({ play: '(prefers-reduced-motion: no-preference)', still: '(prefers-reduced-motion: reduce)' }, ({ conditions }) => {
      const animate = Boolean(conditions?.play);
      setMotion(animate);
      setStage(0);

      if (!animate) return;

      const sheet = '[data-line-sheet]';
      const tl = gsap.timeline({
        repeat: -1,
        paused: true,
        defaults: { ease: 'power2.inOut' },
        onRepeat: () => setStage(0),
      });
      tl.addLabel('input', 0)
        .set(sheet, { autoAlpha: 1, x: -18, y: -76 }, 'input')
        .to('[data-line-claw="feed"]', { rotation: 17, transformOrigin: '0% 100%', duration: .29, yoyo: true, repeat: 1 }, .19)
        .to('[data-line-handle]', { rotation: 18, transformOrigin: '0% 50%', duration: .29, yoyo: true, repeat: 1 }, .19)
        .to(sheet, { x: 0, y: 0, duration: .71 }, .25)
        .to(sheet, { x: 172, duration: .58, ease: 'power1.inOut' }, 1.03)
        .addLabel('layout', 1.61)
        .call(() => setStage(1), [], 'layout')
        .to(sheet, { y: -54, duration: .25 }, 'layout')
        .fromTo('[data-line-scan]', { y: 0 }, { y: 41, duration: .6, ease: 'none', immediateRender: false }, 'layout+=.18')
        .to(sheet, { y: 0, duration: .3 }, 'layout+=.84')
        .to(sheet, { x: 429, duration: .61, ease: 'power1.inOut' }, 'layout+=1.17')
        .addLabel('pages', 3.39)
        .call(() => setStage(2), [], 'pages')
        .to('[data-line-platen]', { y: 29, duration: .26, yoyo: true, repeat: 1 }, 'pages+=.13')
        .to(sheet, { scaleY: .72, transformOrigin: '50% 100%', duration: .18, yoyo: true, repeat: 1 }, 'pages+=.24')
        .addLabel('output', 4.37)
        .call(() => setStage(3), [], 'output')
        .to(sheet, { x: 739, duration: 1.28, ease: 'power1.inOut' }, 'output')
        .to('[data-line-claw="output"]', { rotation: -22, transformOrigin: '0% 100%', duration: .29 }, 'output+=.91')
        .to(sheet, { x: 754, y: -31, duration: .26 }, 'output+=1.28')
        .to('[data-line-claw="output"]', { y: -15, duration: .26 }, 'output+=1.28')
        .to(sheet, { autoAlpha: 0, duration: .27 }, 'output+=1.97')
        .to('[data-line-claw="output"]', { y: 0, rotation: 0, duration: .33 }, 'output+=1.97');
      tl.to('[data-line-belt]', { strokeDashoffset: -85, duration: 5.1, ease: 'none' }, .8);

      let inView = false;
      const refresh = () => {
        const playing = inView && !document.hidden && wantsPlayback.current;
        tl.paused(!playing);
      };
      const observer = new IntersectionObserver(([entry]) => {
        inView = entry.isIntersecting;
        refresh();
      });
      observer.observe(figure);
      document.addEventListener('visibilitychange', refresh);
      control.current = {
        refresh,
        inspect(index) {
          wantsPlayback.current = false;
          refresh();
          tl.seek(frames[index], true);
          setStage(index);
          setPaused(true);
        },
      };
      return () => {
        observer.disconnect();
        document.removeEventListener('visibilitychange', refresh);
        control.current = null;
      };
    });
    return () => media.revert();
  }, []);

  function toggle() {
    wantsPlayback.current = !wantsPlayback.current;
    setPaused(!wantsPlayback.current);
    control.current?.refresh();
  }

  return (
        <figure className="line-machine" ref={scene} data-stage={stages[stage].key} data-motion={motion}>
          <figcaption className="line-machine-bar">
            <span>{text('Imprenta de KrabPdf', 'KrabPdf print shop')}</span>
            <div className="line-machine-tools">
              {motion ? <button className="line-playback" type="button" onClick={toggle} aria-label={
                paused ? text('Reproducir animación', 'Play animation') : text('Pausar animación', 'Pause animation')
              }>
                {paused ? <Play size={16} aria-hidden="true" /> : <Pause size={16} aria-hidden="true" />}
              </button> : <span>{text('Vista fija', 'Still view')}</span>}
            </div>
          </figcaption>
          <PressLineArt label={text(
            'Dos cangrejos operan una línea industrial. Una hoja pasa por la bandeja de entrada, el escáner de composición, la prensa de paginación y la salida de PDF.',
            'Two crabs operate an industrial line. A sheet travels through the feed tray, layout scanner, pagination press, and PDF output.',
          )} />
          <ol className="line-stations" aria-label={text('Etapas del renderizado', 'Rendering stages')}>
            {stages.map(({ key, name, detail, Icon }, index) => {
              const content = <><Icon size={17} strokeWidth={1.5} aria-hidden="true" /><span>{name}</span><small>{detail}</small></>;
              return <li key={key} aria-current={motion && stage === index ? 'step' : undefined}>
                {motion
                  ? <button className="line-station" type="button" aria-label={name} onClick={() => control.current?.inspect(index)}>{content}</button>
                  : <div className="line-station">{content}</div>}
              </li>;
            })}
          </ol>
        </figure>

  );
}
