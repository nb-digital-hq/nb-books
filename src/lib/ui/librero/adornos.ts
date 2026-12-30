/**
 * Lo que decora el librero. Cada adorno es un dibujo propio que se apoya en la
 * balda: su borde de abajo es donde pisa.
 */
export interface Adorno {
  ancho: number;
  alto: number;
  dibujo: string;
}

/** Un degradado; de lado a lado salvo que se diga que va de arriba abajo. */
const tono = (id: string, colores: string, vertical = false) =>
  `<linearGradient id="${id}" ${vertical ? 'x2="0" y2="1"' : ''}>${colores
    .split(' ')
    .map((c, i, t) => `<stop offset="${i / (t.length - 1)}" stop-color="${c}"/>`)
    .join('')}</linearGradient>`;
const redondo = (id: string, colores: string, cx = 0.36, cy = 0.3) =>
  `<radialGradient id="${id}" cx="${cx}" cy="${cy}" r=".8">${colores
    .split(' ')
    .map((c, i, t) => `<stop offset="${i / (t.length - 1)}" stop-color="${c}"/>`)
    .join('')}</radialGradient>`;
const LATON = '#7a5520 #e9c877 #fff0bd #c0913f #6f4b1b';

/** Una hoja apuntada, desde su tallo, girada y con su nervio. */
const hoja = (x: number, y: number, giro: number, largo: number, ancho: number, color: string) =>
  `<g transform="translate(${x} ${y}) rotate(${giro})"><path d="M0 0C${ancho} ${-largo * 0.3} ${ancho * 0.8} ${-largo * 0.75} 0 ${-largo}C${-ancho * 0.8} ${-largo * 0.75} ${-ancho} ${-largo * 0.3} 0 0Z" fill="${color}"/><path d="M0 0V${-largo * 0.88}" stroke="#fff" stroke-opacity=".22" stroke-width=".9"/></g>`;

const maceta = (x: number, y: number, w: number, h: number, relleno: string) =>
  `<path d="M${x} ${y}h${w}l${-w * 0.13} ${h}h${-w * 0.74}Z" fill="${relleno}"/><rect x="${x - 3}" y="${y - 7}" width="${w + 6}" height="11" rx="2.5" fill="${relleno}"/><path d="M${x} ${y + 4}h${w}l-.6 4H${x + 0.6}Z" fill="#000" opacity=".2"/>`;

const ADORNOS_DIBUJADOS = {
  potos: {
    ancho: 108,
    alto: 132,
    dibujo: `<defs>${tono('b', '#8f8a80 #f4f0e7 #ddd6c8 #8c8578')}${tono('h', '#2c6b3a #5da955')}${tono('i', '#1d4f2c #3d8545')}</defs>${[
      [54, 82, -62, 40, 13, 'i'],
      [56, 82, 60, 42, 13, 'i'],
      [50, 80, -30, 52, 14, 'i'],
      [60, 80, 32, 54, 14, 'h'],
      [54, 80, 2, 62, 15, 'h'],
      [46, 82, -84, 36, 12, 'h'],
      [62, 82, 86, 38, 12, 'h'],
      [52, 82, -14, 44, 12, 'h'],
      [58, 82, 16, 42, 12, 'i']
    ]
      .map(([x, y, g, l, a, c]) =>
        hoja(x as number, y as number, g as number, l as number, a as number, `url(#${c})`)
      )
      .join(
        ''
      )}<path d="M34 84C18 92 14 104 16 122M76 84c14 6 18 16 17 30" fill="none" stroke="#2f6a38" stroke-width="2"/>${hoja(16, 122, 205, 20, 8, 'url(#h)')}${hoja(16, 106, 250, 19, 8, 'url(#i)')}${hoja(93, 113, 160, 19, 8, 'url(#h)')}${hoja(91, 98, 110, 18, 8, 'url(#i)')}${maceta(31, 90, 46, 42, 'url(#b)')}`
  },
  helecho: {
    ancho: 118,
    alto: 122,
    dibujo: `<defs>${tono('b', '#5a2d1b #c67648 #a85a35 #552817')}${tono('h', '#2f7038 #7dbb5b', true)}</defs>${[
      -78, -56, -34, -14, 8, 28, 50, 74
    ]
      .map((g, k) => {
        const largo = 62 + ((k * 7) % 15);
        const barbas = Array.from({ length: 11 }, (_, i) => {
          const [y, w] = [-8 - (i * (largo - 10)) / 11, 13 - i];
          return `<path d="M0 ${y}q${w * 0.6} -5 ${w} -1M0 ${y}q${-w * 0.6} -5 ${-w} -1" stroke="url(#h)" stroke-width="3.4" stroke-linecap="round" fill="none"/>`;
        }).join('');
        return `<g transform="translate(59 84) rotate(${g})"><path d="M0 0V${-largo}" stroke="#3b7a3c" stroke-width="1.8"/>${barbas}</g>`;
      })
      .join('')}${maceta(36, 86, 46, 36, 'url(#b)')}`
  },
  cactus: {
    ancho: 66,
    alto: 104,
    dibujo: `<defs>${tono('b', '#23486a #5c93bb #3b6f97 #1c3b58')}${tono('c', '#23582f #69a85c #3f8145 #1f4b2a')}</defs><rect x="10" y="38" width="13" height="26" rx="6.5" fill="url(#c)"/><path d="M15 58q0 10 12 10v8Q9 76 10 58Z" fill="#3a7a40"/><rect x="45" y="28" width="12" height="28" rx="6" fill="url(#c)"/><path d="M52 50q0 12-12 12v8q18 0 17-20Z" fill="#2c6635"/><rect x="21" y="10" width="25" height="68" rx="12.5" fill="url(#c)"/><path d="M27 18v56M33.500 14v60M40 18v56" stroke="#d9f0c4" stroke-opacity=".5" stroke-width="1" stroke-dasharray="1.500 4.500"/><circle cx="33.500" cy="9" r="5" fill="#e2699a"/><circle cx="29" cy="11" r="4" fill="#c94c80"/><circle cx="38" cy="11" r="4" fill="#f08db4"/><circle cx="33.500" cy="10" r="1.800" fill="#ffe08a"/>${maceta(14, 78, 39, 26, 'url(#b)')}`
  },
  suculenta: {
    ancho: 74,
    alto: 60,
    dibujo: `<defs>${tono('b', '#6d6a66 #d8d4cd #b3aea5 #5f5c58')}${tono('h', '#4b8d7a #a9d8b8', true)}${tono('i', '#3b7566 #86c0a4', true)}</defs>${[
      -82, -58, 82, 58, -34, 34
    ]
      .map((g) => hoja(37, 38, g, 27, 9, 'url(#i)'))
      .join('')}${[-70, 70, -45, 45, -20, 20, 0]
      .map((g) => hoja(37, 38, g, 23, 8, 'url(#h)'))
      .join('')}${maceta(17, 40, 40, 20, 'url(#b)')}`
  },
  lengua: {
    ancho: 78,
    alto: 148,
    dibujo: `<defs>${tono('b', '#2b2b2f #6d6d74 #48484e #222226')}${tono('h', '#d9cf74 #2f6b41 #1f5233 #3b7c4b #d9cf74')}</defs>${[
      [-16, 72, 8],
      [15, 80, 8],
      [-7, 100, 9],
      [7, 108, 9],
      [0, 92, 9]
    ]
      .map(([g, l, a]) => hoja(39, 112, g as number, l as number, a as number, 'url(#h)'))
      .join('')}${maceta(16, 110, 46, 38, 'url(#b)')}`
  },
  globo: {
    ancho: 104,
    alto: 142,
    dibujo: `<defs>${redondo('m', '#a9dbe6 #4a93ad #1f536f #0d2c40')}${tono('l', LATON)}${tono('w', '#3a2012 #8a5634 #5e361f #2c170c')}</defs><ellipse cx="52" cy="137" rx="33" ry="5" fill="url(#w)"/><path d="M20 128h64l5 9H15Z" fill="url(#w)"/><path d="M46 108h12l5 21H41Z" fill="url(#l)"/><path d="M79 14A54 54 0 0 1 52 112" fill="none" stroke="url(#l)" stroke-width="5"/><path d="M80 12 25 100" stroke="#b98d3f" stroke-width="3"/><circle cx="52" cy="58" r="42" fill="url(#m)"/><g fill="#c9b277" stroke="#8f7a45" stroke-width=".6"><path d="M25 34q8-11 21-13l6 5-5 8 4 6-9 5-3 9-9-4-7-7Z"/><path d="M40 58l11 3 7 9-5 9-5 12-6-3-1-13-6-9Z"/><path d="M62 27l13-1 10 11 5 12-8 3-5-6-9 2-5-9 3-6Z"/><path d="M66 56l12 1 6 7-5 13-8 9-5-12-6-8Z"/></g><path d="M12 47q40 15 80 0M10 62q42 16 84 0M18 82q34 13 68 0M52 16q-24 42 0 84M52 16q24 42 0 84" fill="none" stroke="#fff" stroke-opacity=".18" stroke-width=".8"/><ellipse cx="37" cy="35" rx="15" ry="10" fill="#fff" opacity=".22" transform="rotate(-35 37 35)"/>`
  },
  reloj: {
    ancho: 92,
    alto: 104,
    dibujo: `<defs>${tono('w', '#4a2714 #a96a3e #7c4726 #3a1d0e')}${tono('l', LATON)}${redondo('e', '#fffdf2 #efe3c4 #cdb98c')}</defs><path d="M46 3C70 3 82 24 82 48v48H10V48C10 24 22 3 46 3Z" fill="url(#w)"/><path d="M46 9c20 0 30 18 30 39v42H16V48C16 27 26 9 46 9Z" fill="none" stroke="#e0a874" stroke-opacity=".35"/><rect x="4" y="94" width="84" height="10" rx="2" fill="url(#w)"/><circle cx="46" cy="46" r="28" fill="url(#l)"/><circle cx="46" cy="46" r="24" fill="url(#e)"/>${Array.from(
      { length: 12 },
      (_, i) =>
        `<path d="M46 25.500v${i % 3 ? 3 : 5.5}" stroke="#3a2616" stroke-width="${i % 3 ? 1 : 2}" transform="rotate(${i * 30} 46 46)"/>`
    ).join(
      ''
    )}<path d="m46 46-9-8" stroke="#241610" stroke-width="3" stroke-linecap="round"/><path d="m46 46 10-14" stroke="#241610" stroke-width="2" stroke-linecap="round"/><circle cx="46" cy="46" r="2.400" fill="#8b5a21"/><path d="M28 36q8-13 22-12" stroke="#fff" stroke-opacity=".6" stroke-width="3" fill="none" stroke-linecap="round"/><path d="M34 84h24" stroke="url(#l)" stroke-width="3" stroke-linecap="round"/>`
  },
  lampara: {
    ancho: 118,
    alto: 138,
    dibujo: `<defs>${tono('l', LATON)}${tono('v', '#3d9b69 #1c6b45 #0c3f28', true)}<radialGradient id="r" cx=".5" cy="0" r="1"><stop stop-color="#ffe9a8" stop-opacity=".75"/><stop offset="1" stop-color="#ffd76a" stop-opacity="0"/></radialGradient></defs><path d="M16 48h86l14 86H2Z" fill="url(#r)"/><ellipse cx="59" cy="132" rx="31" ry="6" fill="url(#l)"/><path d="M42 124h34l4 7H38Z" fill="url(#l)"/><rect x="56" y="44" width="6" height="82" rx="2" fill="url(#l)"/><circle cx="59" cy="100" r="5.500" fill="url(#l)"/><path d="M12 46C14 20 32 12 59 12s45 8 47 34Z" fill="url(#v)"/><path d="M21 36c5-12 17-17 33-18" stroke="#c9f7da" stroke-opacity=".6" stroke-width="4" stroke-linecap="round" fill="none"/><rect x="10" y="44" width="98" height="5" rx="2.500" fill="url(#l)"/><path d="M53 12h12l-2-8h-8Z" fill="url(#l)"/><path d="M80 49v24" stroke="#d8b25f" stroke-width="1.200"/><circle cx="80" cy="75" r="2.600" fill="#f0d08a"/>`
  },
  vela: {
    ancho: 58,
    alto: 128,
    dibujo: `<defs>${tono('l', LATON)}${tono('c', '#d9c9a4 #fffaf0 #f1e4c6 #bfae87')}<radialGradient id="h"><stop stop-color="#ffd876" stop-opacity=".7"/><stop offset="1" stop-color="#ffb52e" stop-opacity="0"/></radialGradient><radialGradient id="f" cx=".5" cy=".75" r=".7"><stop stop-color="#fffbe0"/><stop offset=".5" stop-color="#ffc845"/><stop offset="1" stop-color="#f07b1a"/></radialGradient></defs><circle cx="29" cy="26" r="26" fill="url(#h)"/><path d="M29 8c7 9 8 14 8 18a8 8 0 0 1-16 0c0-4 1-9 8-18Z" fill="url(#f)"/><path d="M29 30v8" stroke="#3a2a1a" stroke-width="1.600"/><path d="M21 39q8-5 16 0v48H21Z" fill="url(#c)"/><path d="M21 42q3 1 3 10t3 1V40Z" fill="#fff8e6"/><path d="M15 86h28l-4 9H19Z" fill="url(#l)"/><path d="M26 95h6l3 21H23Z" fill="url(#l)"/><circle cx="29" cy="102" r="5" fill="url(#l)"/><ellipse cx="29" cy="121" rx="23" ry="7" fill="url(#l)"/>`
  },
  arena: {
    ancho: 62,
    alto: 104,
    dibujo: `<defs>${tono('w', '#4b2814 #b57445 #834c29 #3b1e0f')}<linearGradient id="g"><stop stop-color="#cfe6ea" stop-opacity=".75"/><stop offset=".35" stop-color="#fff" stop-opacity=".25"/><stop offset="1" stop-color="#9cc0c8" stop-opacity=".7"/></linearGradient>${tono('s', '#c99a4f #f0cf8c #b9873c')}</defs><path d="M11 10v84M51 10v84" stroke="url(#w)" stroke-width="5"/><path d="M17 12h28c0 22-11 30-11 40s11 18 11 40H17c0-22 11-30 11-40S17 34 17 12Z" fill="url(#g)" stroke="#a9c6cb" stroke-width="1"/><path d="M21 30h20c-3 9-8 14-9 21h-2c-1-7-6-12-9-21Z" fill="url(#s)"/><path d="M31 50v32" stroke="#e8c27a" stroke-width="1.400"/><path d="M18 92c1-8 7-13 13-14 6 1 12 6 13 14Z" fill="url(#s)"/><rect x="4" y="3" width="54" height="9" rx="2.500" fill="url(#w)"/><rect x="4" y="94" width="54" height="10" rx="2.500" fill="url(#w)"/>`
  },
  gato: {
    ancho: 132,
    alto: 66,
    dibujo: `<defs>${redondo('p', '#f2ab62 #d9823a #a4541f', 0.4, 0.15)}${redondo('c', '#f7b974 #de8a41 #b2602a', 0.4, 0.25)}</defs><path d="M20 64C6 60 10 26 44 15c30-10 72 0 80 27 4 14-3 22-10 22Z" fill="url(#p)"/><path d="M58 13q3 9 0 17M72 12q5 9 2 19M86 15q6 8 4 18M99 22q7 7 6 15" stroke="#8e4517" stroke-opacity=".6" stroke-width="4.500" stroke-linecap="round" fill="none"/><path d="M118 40c12 8 11 24-6 24H46c-8 0-8-10 0-10h54c10 0 8-9 14-14Z" fill="#c8712e"/><path d="M58 54v10M72 54v10M86 54v10" stroke="#8e4517" stroke-opacity=".5" stroke-width="4"/><path d="M14 36 12 17l15 9ZM52 34l3-18-15 9Z" fill="#cf7a35"/><path d="m16 31-1-9 8 5ZM50 30l2-8-8 4Z" fill="#f3b9a0"/><ellipse cx="33" cy="42" rx="23" ry="20" fill="url(#c)"/><path d="M33 23v8M26 24l2 6M40 24l-2 6" stroke="#8e4517" stroke-opacity=".6" stroke-width="3" stroke-linecap="round"/><ellipse cx="33" cy="51" rx="11" ry="8" fill="#ffe9cf"/><path d="M18 42q5 5 9 0M39 42q5 5 9 0" stroke="#4b2510" stroke-width="2" fill="none" stroke-linecap="round"/><path d="M30.500 46.500h5l-2.500 3Z" fill="#c55d5a"/><path d="M33 49.500q-3 5-6 2M33 49.500q3 5 6 2" stroke="#6b3517" stroke-width="1.300" fill="none" stroke-linecap="round"/><path d="M21 49 7 46M21 52 8 54M45 49l14-3M45 52l13 2" stroke="#fff" stroke-opacity=".7" stroke-width=".9"/><ellipse cx="26" cy="61" rx="9" ry="4.500" fill="#ffe9cf"/>`
  },
  taza: {
    ancho: 70,
    alto: 76,
    dibujo: `<defs>${tono('t', '#1f4a5c #6fb1c4 #3f8499 #17394a')}</defs><path d="M27 24c-5-7 5-9 0-18M40 24c-5-7 5-9 0-20" stroke="#fff" stroke-opacity=".5" stroke-width="3" stroke-linecap="round" fill="none"/><path d="M51 38c17-4 18 20-3 21" fill="none" stroke="#377a90" stroke-width="6"/><path d="M9 32h46v24c0 10-6 15-14 15H23C15 71 9 66 9 56Z" fill="url(#t)"/><ellipse cx="32" cy="32" rx="23" ry="5" fill="#9fd0de"/><ellipse cx="32" cy="32.500" rx="19.500" ry="3.700" fill="#4a2614"/><path d="M9 46h46v5H9Z" fill="#f2ead8" opacity=".85"/><ellipse cx="32" cy="72.500" rx="27" ry="3.500" fill="#e8dfcc"/>`
  },
  farol: {
    ancho: 70,
    alto: 124,
    dibujo: `<defs>${tono('n', '#15171a #575c63 #2f3338 #101214')}<radialGradient id="l" cx=".5" cy=".6" r=".7"><stop stop-color="#fff6c9"/><stop offset=".45" stop-color="#ffcf62"/><stop offset="1" stop-color="#d9822b"/></radialGradient><radialGradient id="h"><stop stop-color="#ffd36b" stop-opacity=".55"/><stop offset="1" stop-color="#ffb52e" stop-opacity="0"/></radialGradient></defs><ellipse cx="35" cy="78" rx="35" ry="46" fill="url(#h)"/><path d="M23 24a12 14 0 0 1 24 0" fill="none" stroke="#3a3e44" stroke-width="3.500"/><path d="M35 18 58 42H12Z" fill="url(#n)"/><rect x="14" y="42" width="42" height="68" fill="url(#l)"/><path d="M35 62c5 7 6 11 6 14a6 6 0 0 1-12 0c0-3 1-7 6-14Z" fill="#fffbe6"/><path d="M29 86h12v22H29Z" fill="#fff3d3"/><path d="M14 42v68M56 42v68M35 42v68M14 64h42" stroke="url(#n)" stroke-width="3.500"/><rect x="8" y="108" width="54" height="16" rx="2" fill="url(#n)"/>`
  },
  cuadro: {
    ancho: 104,
    alto: 122,
    dibujo: `<defs>${tono('l', LATON)}${tono('c', '#2b3a67 #a75d7d #f2a65a #ffd98a', true)}${tono('m', '#4b5a86 #2a3157', true)}</defs><path d="m52 6 38 114h-8L52 30Z" fill="#2a1b10"/><rect x="4" y="8" width="96" height="114" rx="2" fill="url(#l)"/><rect x="9" y="13" width="86" height="104" fill="#5c3f16"/><rect x="11" y="15" width="82" height="100" fill="#f4ecdb"/><rect x="19" y="23" width="66" height="84" fill="url(#c)"/><circle cx="60" cy="66" r="9" fill="#fff1c4"/><path d="m19 82 15-19 12 13 13-20 14 22 12-9v38H19Z" fill="url(#m)"/><path d="M19 92q18-9 35-1t31-3v19H19Z" fill="#1d2744"/><path d="M52 91h16M55 95h10M57 99h6" stroke="#ffd98a" stroke-opacity=".7" stroke-width="1.500"/><path d="m11 15 30 0-30 46Z" fill="#fff" opacity=".12"/>`
  },
  buho: {
    ancho: 74,
    alto: 94,
    dibujo: `<defs>${tono('b', '#4a3a2c #a88b68 #7d644a #3d2f23')}${redondo('v', '#f6e8cd #dcc49b #a98c60')}${redondo('o', '#ffe27a #f0a91f #a86508')}${tono('p', '#54524f #a9a69f #7b7873 #474542')}</defs><rect x="8" y="85" width="58" height="9" rx="2" fill="url(#p)"/><path d="M13 27C12 14 9 7 11 3c6 6 12 8 26 8S57 9 63 3c2 4-1 11-2 24 7 16 8 58-24 60C5 85 6 43 13 27Z" fill="url(#b)"/><path d="M37 42c15 0 20 12 18 24S46 84 37 84s-16-6-18-18 3-24 18-24Z" fill="url(#v)"/><path d="M26 54q3 5 6 0 3 5 6 0 3 5 6 0 3 5 5 0M25 63q3 5 6 0 3 5 6 0 3 5 6 0 3 5 6 0M28 72q3 5 6 0 3 5 6 0 3 5 6 0" fill="none" stroke="#7d5f38" stroke-width="1.500"/><circle cx="24" cy="29" r="13.500" fill="#e9d6b1"/><circle cx="50" cy="29" r="13.500" fill="#e9d6b1"/><circle cx="24" cy="29" r="9" fill="url(#o)"/><circle cx="50" cy="29" r="9" fill="url(#o)"/><circle cx="25" cy="29" r="5" fill="#1b120b"/><circle cx="49" cy="29" r="5" fill="#1b120b"/><circle cx="27" cy="27" r="1.700" fill="#fff"/><circle cx="51" cy="27" r="1.700" fill="#fff"/><path d="m32 35 5-4 5 4-5 9Z" fill="#d9912b"/><path d="M10 45c-4 14-2 28 8 36-3-12-3-24 0-34ZM64 45c4 14 2 28-8 36 3-12 3-24 0-34Z" fill="#4e3b2a"/><path d="M27 84v5M31 84v5M43 84v5M47 84v5" stroke="#d9912b" stroke-width="3" stroke-linecap="round"/>`
  }
} satisfies Record<string, Adorno>;

export type NombreDeAdorno = keyof typeof ADORNOS_DIBUJADOS;
export const ADORNOS: Record<NombreDeAdorno, Adorno> = ADORNOS_DIBUJADOS;

export function imagenDeAdorno(nombre: NombreDeAdorno): string {
  const { ancho, alto, dibujo } = ADORNOS[nombre];
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${ancho} ${alto}" width="${ancho}" height="${alto}">${dibujo}</svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}
