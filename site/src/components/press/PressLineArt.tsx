import { useId } from 'react';

function Crab({ x, y, facing = 1 }: { x: number; y: number; facing?: 1 | -1 }) {
  return (
    <g transform={`translate(${x} ${y}) scale(${facing} 1)`} stroke="#111715" strokeWidth="2.6" strokeLinejoin="round">
      <path d="M-23 5l-16 7-5 10m23-9-11 13m52-20 14 8 4 11m-21-9 10 12" fill="none" stroke="#f19667" strokeWidth="4" />
      <path d="M-22-9l-13-5-8-11-8 7 3 12 13 7 12-1" fill="#ec835c" />
      <path d="M-24-9Q-19-20 0-20t24 11l4 14-7 11h-42l-7-11z" fill="#f19667" />
      <path d="M-21 7q21 10 42 0l-4 9h-34z" fill="#c75c3d" stroke="none" />
      <path d="M-11-16v-10m22 10v-10" stroke="#f19667" strokeWidth="4" />
      <circle cx="-11" cy="-26" r="5.5" fill="#f7ead4" />
      <circle cx="11" cy="-26" r="5.5" fill="#f7ead4" />
      <path d="M-10-27v2m22-2v2" strokeWidth="2" />
      <path d="M-4-2h8" strokeLinecap="round" />
      <g data-line-claw={facing === 1 ? 'feed' : 'output'}>
        <path d="M22-5l11-3 6-15 9 2-1 13-9 11H24" fill="#d66e4b" />
        <path d="M38-21l-5-10 4-10 7 8 5-2 2-9 8 4 2 11-7 9-10 2z" fill="#f19667" />
      </g>
    </g>
  );
}

export default function PressLineArt({ label }: { label: string }) {
  const patternId = useId();
  return (
    <svg className="line-art" viewBox="0 0 1100 290" role="img" aria-label={label} fill="none">
      <defs>
        <pattern id={patternId} width="22" height="22" patternUnits="userSpaceOnUse">
          <circle cx="1" cy="1" r="1" fill="#536259" />
        </pattern>
      </defs>
      <path d="M42 14h1016v252H42z" fill={`url(#${patternId})`} opacity=".55" />
      <path d="M43 40V15h25m964 0h25v25M43 241v25h25m964 0h25v-25" stroke="#67766c" strokeWidth="1.5" />
      <path d="M70 239h960M258 31v151m247-151v151m247-151v151" stroke="#4d5a51" strokeDasharray="3 7" />
      <path d="M118 204h848v19H118z" fill="#28332d" stroke="#74847a" strokeWidth="2" />
      <path d="M132 202h820c13 0 23 10 23 22s-10 20-23 20H132c-13 0-23-8-23-20s10-22 23-22z" fill="#202a25" stroke="#91a199" strokeWidth="2" />
      <path d="M132 211h820c8 0 14 6 14 13s-6 12-14 12H132c-8 0-14-5-14-12s6-13 14-13z" fill="#131b17" stroke="#4b6055" strokeWidth="2" />
      <path data-line-belt d="M138 224h808" stroke="#6b7b72" strokeWidth="4" strokeDasharray="4 13" />
      <path d="M180 244v16h-11m238-16v16h-11m306-16v16h11m202-16v16h11" stroke="#65766a" strokeWidth="4" />
      <circle cx="134" cy="224" r="9" stroke="#a3b2a7" strokeWidth="2" />
      <circle cx="950" cy="224" r="9" stroke="#a3b2a7" strokeWidth="2" />

      {/* Feed tray and start handle. */}
      <g transform="translate(145 0)">
        <path d="M0 113h67l21 57v32H10v-32z" fill="#394940" stroke="#97a99d" strokeWidth="2" />
        <path d="M15 118h40l18 47H26z" fill="#17231c" stroke="#708477" strokeWidth="2" />
        <path d="M24 173h49v18H24z" fill="#24332b" stroke="#84968a" strokeWidth="2" />
        <path d="M26 133h25m-21 10h25m-20 10h25" stroke="#a2b4a8" strokeWidth="2" />
        <path d="M10 173v-25" stroke="#a9b9ae" strokeWidth="3" />
        <path data-line-handle d="M10 153L0 142H-8" stroke="#f19667" strokeWidth="5" strokeLinecap="round" />
      </g>
      <Crab x={104} y={209} />

      {/* Composition station and alignment scanner. */}
      <g transform="translate(297 0)" strokeWidth="2" strokeLinejoin="round">
        <path d="M0 201V83l18-20h127l22 20v118h-23v-27H23v27z" fill="#43574b" stroke="#9ead9f" />
        <path d="M23 92h121v66H23z" fill="#1b2b22" stroke="#a7b9aa" />
        <path d="M34 104h47v41H34zm54 0h43v9H88zm0 16h43m-43 8h43m-43 8h28" fill="#2b4033" stroke="#7f9b86" />
        <path d="M27 86h112" stroke="#728f7c" />
        <path data-line-scan d="M28 103h111" stroke="#d7ff70" strokeWidth="3" />
        <path d="M24 184h99m-87 9h112" stroke="#6b8473" />
      </g>

      {/* Pagination station, with a moving platen above the conveyor. */}
      <g transform="translate(553 0)" strokeWidth="2" strokeLinejoin="round">
        <path d="M0 204V72l19-16h126l17 16v132h-24V99H25v105z" fill="#4a6053" stroke="#a0b7a8" />
        <path d="M14 78h134v22H14z" fill="#30453a" stroke="#a2b2a6" />
        <path d="M21 83h37m67 5h14m-133 24v75m149-75v75" stroke="#7c9585" />
        <g data-line-platen>
          <path d="M60 100h42v35H60z" fill="#7b9985" stroke="#b3c5b8" />
          <path d="M41 133h79v15H41z" fill="#a2b8a8" stroke="#d0dfd4" />
          <path d="M45 145h71v7H45z" fill="#476252" stroke="#9cac9f" />
        </g>
        <path d="M28 187h107v12H28z" fill="#576e5e" stroke="#a2b9a8" />
        <circle cx="114" cy="89" r="3" fill="#d7ff70" stroke="none" />
      </g>

      {/* Output gate and the operator taking the completed file. */}
      <g transform="translate(826 0)" strokeWidth="2" strokeLinejoin="round">
        <path d="M0 202V127l13-17h69l14 17v75H78v-52H19v52z" fill="#4a6053" stroke="#9db3a3" />
        <path d="M19 124h58v16H19z" fill="#1e3026" stroke="#7f9989" />
        <path d="M27 132h22m5 0h3m8 0h5" stroke="#b6cebd" />
      </g>
      <Crab x={986} y={211} facing={-1} />

      {/* A single sheet travels between every station. */}
      <g data-line-sheet>
        <path d="M185 165h23l11 11v26h-34z" fill="#d7ff70" stroke="#152519" strokeWidth="2" />
        <path d="M208 166v10h10" stroke="#425b2c" strokeWidth="2" />
        <path data-line-mark="source" d="M194 177l-4 4 4 4m11-8 4 4-4 4m-4-10-3 12" stroke="#344720" strokeWidth="1.6" />
        <path data-line-mark="layout" d="M191 179h10v15h-10zm14 0h7m-7 4h7m-7 4h7m-7 4h7" stroke="#344720" strokeWidth="1.6" />
        <path data-line-mark="pages" d="M190 177h17v18h-17zm4-4h17v18m-17-10h8m-8 5h8" stroke="#344720" strokeWidth="1.6" />
        <path data-line-mark="pdf" d="M191 181h5v5h-5v7m8-12h5v12h-5zm9 12v-12h5m-5 5h4" stroke="#344720" strokeWidth="1.6" />
      </g>

      <g className="line-static-path" stroke="#c6d6c9" strokeWidth="2">
        <path d="M167 102h25v24h-25zm177 9h21v28h-21zm13 3h7m-7 7h7m-7 7h7m234 32h21v23h-21zm5-5h21v23m246-25h20l7 7v25h-27z" fill="#d7ff70" stroke="#263b2b" />
        <path d="M174 114h11m165 8h9m-9 5h9m247 38h9m-9 6h9m258-1h12m-12 6h14" stroke="#263b2b" />
      </g>
    </svg>
  );
}
