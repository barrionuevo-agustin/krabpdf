import type { DocumentTemplate } from './specimens';

export const technicalSheet: DocumentTemplate = {
  font: 'IBM Plex Sans',
  html: text => `<article class="sheet">
  <header>
    <span>${text('FORMA / COMPONENTES', 'FORMA / COMPONENTS')}</span>
    <span>FT–018 · REV. B</span>
  </header>

  <p class="kicker">${text('FICHA TÉCNICA', 'TECHNICAL DATASHEET')}</p>
  <h1>${text('Placa de<br>montaje.', 'Mounting<br>plate.')}</h1>

  <figure>
    <figcaption>${text('Vista frontal', 'Front view')} <span>REF. PM–180</span></figcaption>
    <svg
      viewBox="0 0 640 308"
      role="img"
      aria-label="${text('Placa de 180 por 90 milímetros con cuatro perforaciones de 8 milímetros', '180 by 90 millimeter plate with four 8 millimeter holes')}"
    >
      <path d="M109 65H509V265H109Z" fill="#e44d26" fill-opacity=".08" stroke="#141413" stroke-width="2"/>
      <g fill="none" stroke="#8a8179" stroke-dasharray="5 5">
        <path d="M131 65V265M487 65V265M109 87H509M109 243H509"/>
      </g>
      <g fill="#f7f5f0" stroke="#141413" stroke-width="2">
        <circle cx="131" cy="87" r="8.9"/>
        <circle cx="487" cy="87" r="8.9"/>
        <circle cx="131" cy="243" r="8.9"/>
        <circle cx="487" cy="243" r="8.9"/>
      </g>
      <g fill="none" stroke="#e44d26" stroke-width="1.5">
        <path d="M109 57V31M509 57V31M109 39H509M109 39L120 34M109 39L120 44M509 39L498 34M509 39L498 44"/>
        <path d="M517 65H557M517 265H557M547 65V265M547 65L542 76M547 65L552 76M547 265L542 254M547 265L552 254"/>
        <path d="M137 249L170 286H221"/>
      </g>
      <g fill="#141413" font-size="15">
        <text x="309" y="26" text-anchor="middle">180 mm</text>
        <text x="564" y="171">90 mm</text>
        <text x="229" y="291">Ø 8 mm</text>
      </g>
    </svg>
  </figure>

  <dl>
    <div>
      <dt>Material</dt>
      <dd>${text('Aluminio 6061-T6', '6061-T6 aluminum')}</dd>
    </div>
    <div>
      <dt>${text('Dimensiones', 'Dimensions')}</dt>
      <dd>180 × 90 × 4 mm</dd>
    </div>
    <div>
      <dt>${text('Perforaciones', 'Holes')}</dt>
      <dd>4 × Ø 8 mm</dd>
    </div>
    <div>
      <dt>${text('Tolerancia general', 'General tolerance')}</dt>
      <dd>${text('±0,2 mm', '±0.2 mm')}</dd>
    </div>
  </dl>

  <footer>
    <span>${text('COTAS EN MILÍMETROS', 'DIMENSIONS IN MILLIMETERS')}</span>
    <span>01 / 01</span>
  </footer>
</article>`,
  css: `:root {
  --sans: 'IBM Plex Sans', Arial, sans-serif;
  --accent: #e44d26;
}

@page {
  size: A4;
  margin: 0;
}

.sheet {
  min-height: 297mm;
  padding: 66px 64px 56px;
  display: flex;
  flex-direction: column;
}

header, footer {
  display: flex;
  justify-content: space-between;
  font: 15px var(--mono);
}

header {
  border-bottom: 1px solid #141413;
  padding-bottom: 23px;
}

.kicker {
  margin: 42px 0 8px;
  color: var(--accent);
  font: 17px var(--mono);
}

h1 {
  margin: 0 0 26px;
  font: 600 88px/.89 var(--sans);
  letter-spacing: -.055em;
}

figure {
  margin: 0;
  border-top: 1px solid #141413;
  padding-top: 14px;
}

figcaption {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  font: 500 21px var(--sans);
}

figcaption span {
  font: 14px var(--mono);
}

svg {
  display: block;
  width: 100%;
  margin-top: 12px;
  font-family: var(--mono);
}

dl {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  column-gap: 27px;
  margin: 16px 0 18px;
}

dl div {
  padding: 8px 0;
  border-top: 1px solid #b6b0a7;
}

dt {
  margin-bottom: 5px;
  font: 500 18px var(--sans);
}

dd {
  margin: 0;
  font: 18px var(--mono);
}

footer {
  margin-top: auto;
  padding-top: 15px;
  border-top: 1px solid #b6b0a7;
  color: #66625d;
}`,
};

export const projectPlan: DocumentTemplate = {
  font: 'Barlow Condensed',
  html: text => `<article class="plan">
  <header>
    <span>ESTUDIO FORMA</span>
    <span>${text('PROYECTO', 'PROJECT')} / P–026</span>
  </header>

  <p class="kicker">${text('PLAN DE PROYECTO', 'PROJECT PLAN')}</p>
  <h1>${text('Edición<br>de otoño.', 'Autumn<br>edition.')}</h1>

  <dl class="details">
    <div>
      <dt>${text('Cliente', 'Client')}</dt>
      <dd>Editorial Norte</dd>
    </div>
    <div>
      <dt>${text('Período', 'Period')}</dt>
      <dd>01–26 JUN 2026</dd>
    </div>
    <div>
      <dt>${text('Entrega', 'Delivery')}</dt>
      <dd>26.06.2026</dd>
    </div>
  </dl>

  <section class="schedule" aria-labelledby="schedule-title">
    <h2 id="schedule-title">${text('Cronograma', 'Schedule')}</h2>
    <div class="weeks" aria-hidden="true">
      <span>JUN</span>
      <span>01–05</span>
      <span>08–12</span>
      <span>15–19</span>
      <span>22–26</span>
    </div>
    <ol>
      <li>
        <div>
          <strong>${text('Concepto', 'Concept')}</strong>
          <small>01–05 JUN</small>
        </div>
        <div class="track" aria-hidden="true">
          <span style="grid-column: 1 / 2"></span>
        </div>
      </li>
      <li>
        <div>
          <strong>${text('Diseño', 'Design')}</strong>
          <small>08–19 JUN</small>
        </div>
        <div class="track" aria-hidden="true">
          <span style="grid-column: 2 / 4"></span>
        </div>
      </li>
      <li>
        <div>
          <strong>${text('Correcciones', 'Revisions')}</strong>
          <small>15–19 JUN</small>
        </div>
        <div class="track" aria-hidden="true">
          <span style="grid-column: 3 / 4"></span>
        </div>
      </li>
      <li>
        <div>
          <strong>${text('Preimpresión', 'Prepress')}</strong>
          <small>22–26 JUN</small>
        </div>
        <div class="track" aria-hidden="true">
          <span style="grid-column: 4 / 5"></span>
        </div>
      </li>
    </ol>
  </section>

  <div class="deliverable">
    <span>${text('ENTREGABLE', 'DELIVERABLE')}</span>
    <strong>${text('Archivos finales listos para imprenta', 'Print-ready final files')}</strong>
  </div>
  <footer>
    <span>ESTUDIO FORMA</span>
    <span>01 / 01</span>
  </footer>
</article>`,
  css: `:root {
  --display: 'Barlow Condensed', 'Arial Narrow', sans-serif;
  --accent: #e44d26;
}

@page {
  size: A4;
  margin: 0;
}

.plan {
  min-height: 297mm;
  padding: 66px 64px 56px;
  display: flex;
  flex-direction: column;
}

header, footer {
  display: flex;
  justify-content: space-between;
  font: 15px var(--mono);
}

header {
  border-bottom: 1px solid #141413;
  padding-bottom: 23px;
}

.kicker {
  margin: 43px 0 5px;
  color: var(--accent);
  font: 17px var(--mono);
}

h1 {
  margin: 0 0 31px;
  font: 600 118px/.79 var(--display);
  letter-spacing: -.035em;
}

.details {
  display: grid;
  grid-template-columns: 1fr 1fr .8fr;
  gap: 12px;
  margin: 0;
  padding: 15px 0;
  border-block: 1px solid #141413;
}

dt, dd {
  font: 14px var(--mono);
}

dt {
  margin-bottom: 6px;
  color: #66625d;
  text-transform: uppercase;
}

dd {
  margin: 0;
  font-size: 17px;
}

.schedule {
  margin-top: 32px;
}

h2 {
  margin: 0 0 13px;
  font: 600 40px/1 var(--display);
}

.weeks {
  display: grid;
  grid-template-columns: 2fr repeat(4, 1fr);
  padding-bottom: 10px;
  font: 14px var(--mono);
}

.weeks span:not(:first-child) {
  text-align: center;
}

ol {
  list-style: none;
  margin: 0;
  padding: 0;
  border-top: 1px solid #141413;
}

li {
  display: grid;
  grid-template-columns: 1fr 2fr;
  min-height: 62px;
  border-bottom: 1px solid #b6b0a7;
}

li div:first-child {
  align-self: center;
}

li strong {
  display: block;
  font: 600 24px/1.05 var(--display);
}

small {
  display: block;
  margin-top: 3px;
  color: #66625d;
  font: 12px var(--mono);
}

.track {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  align-items: center;
  border-inline: 1px solid #d5d0c8;
  background: repeating-linear-gradient(to right, transparent 0 calc(25% - 1px), #d5d0c8 calc(25% - 1px) 25%);
}

.track span {
  height: 12px;
  margin-inline: 5px;
  background: var(--accent);
}

.deliverable {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 16px;
  padding-top: 16px;
  font: 14px var(--mono);
}

.deliverable strong {
  font: 600 25px var(--display);
}

footer {
  margin-top: auto;
  padding-top: 15px;
  border-top: 1px solid #b6b0a7;
  color: #66625d;
}`,
};

export const certificate: DocumentTemplate = {
  font: 'Source Serif 4',
  html: text => `<article class="certificate">
  <header>
    <span>ESTUDIO FORMA</span>
    <span>${text('FORMA / TALLERES', 'FORMA / WORKSHOPS')}</span>
  </header>

  <div class="frame">
    <div class="seal" aria-hidden="true">EF</div>
    <p class="kicker">${text('CONSTANCIA DE PARTICIPACIÓN', 'CERTIFICATE OF PARTICIPATION')}</p>
    <h1>${text('Certificado', 'Certificate')}</h1>
    <p class="recipient">Lucía Montes</p>
    <p class="citation">${text('Por completar el taller de', 'For completing the workshop')}<br><strong>${text('Composición y tipografía editorial', 'Editorial Layout and Typography')}</strong>.</p>

    <dl>
      <div>
        <dt>${text('Emitido', 'Issued')}</dt>
        <dd>26.06.2026</dd>
      </div>
      <div>
        <dt>${text('Duración', 'Duration')}</dt>
        <dd>${text('12 HORAS', '12 HOURS')}</dd>
      </div>
    </dl>

    <div class="issuer">
      <strong>Estudio Forma</strong>
      <span>${text('COORDINACIÓN ACADÉMICA', 'ACADEMIC COORDINATION')}</span>
    </div>
  </div>

  <footer>
    <span>${text('FOLIO', 'REF.')} EF–2026–024</span>
    <span>01 / 01</span>
  </footer>
</article>`,
  css: `:root {
  --serif: 'Source Serif 4', Georgia, serif;
  --accent: #e44d26;
}

@page {
  size: A4;
  margin: 0;
}

.certificate {
  min-height: 297mm;
  padding: 66px 64px 56px;
  display: flex;
  flex-direction: column;
}

header, footer {
  display: flex;
  justify-content: space-between;
  font: 15px var(--mono);
}

header {
  border-bottom: 1px solid #141413;
  padding-bottom: 23px;
}

.frame {
  margin: auto 0;
  padding: 46px 36px 36px;
  border: 1px solid #141413;
  outline: 1px solid #b6b0a7;
  outline-offset: -10px;
  text-align: center;
}

.seal {
  display: grid;
  place-items: center;
  width: 86px;
  height: 86px;
  margin: 0 auto 29px;
  border: 1px solid var(--accent);
  outline: 1px solid var(--accent);
  outline-offset: -6px;
  border-radius: 50%;
  color: var(--accent);
  font: 500 27px var(--serif);
}

.kicker {
  margin: 0 0 11px;
  font: 15px var(--mono);
  letter-spacing: .085em;
}

h1 {
  margin: 0;
  font: 500 84px/.98 var(--serif);
  letter-spacing: -.055em;
}

.recipient {
  margin: 30px 0 14px;
  color: var(--accent);
  font: 500 48px/1.05 var(--serif);
  letter-spacing: -.035em;
}

.citation {
  margin: 0;
  font: 23px/1.45 var(--serif);
}

.citation strong {
  font-weight: 600;
}

dl {
  display: flex;
  justify-content: center;
  gap: 32px;
  margin: 38px 0 43px;
  font: 16px var(--mono);
}

dt {
  margin-bottom: 5px;
  color: #66625d;
  text-transform: uppercase;
  font-size: 12px;
}

dd {
  margin: 0;
}

.issuer {
  width: min(100%, 290px);
  margin: 0 auto;
  padding-top: 12px;
  border-top: 1px solid #141413;
}

.issuer strong {
  display: block;
  font: 500 24px var(--serif);
}

.issuer span {
  display: block;
  margin-top: 5px;
  font: 12px var(--mono);
}

footer {
  padding-top: 15px;
  border-top: 1px solid #b6b0a7;
  color: #66625d;
}`,
};
