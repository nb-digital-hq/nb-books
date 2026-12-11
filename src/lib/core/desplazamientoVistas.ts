/**
 * Recordar y devolver el desplazamiento de cada vista.
 *
 * Aparte de la página principal y cargado bajo demanda: la página principal entra
 * en el paquete de arranque, que tiene un presupuesto de 250 KB
 * (`performance-budgets.md`, sección 4.11), y esto solo hace falta después de
 * pintar la primera vista.
 */

const CLAVE = 'nb-books:desplazamiento';
const MAXIMO = 10_000_000;

/** Cuánto se había bajado en cada vista, en píxeles. Se lee una vez. */
const porVista = leer();

function leer(): Record<string, number> {
  try {
    const crudo = JSON.parse(localStorage.getItem(CLAVE) ?? '{}') as unknown;
    if (!crudo || typeof crudo !== 'object' || Array.isArray(crudo)) return {};
    const limpio: Record<string, number> = {};
    for (const [vista, y] of Object.entries(crudo)) {
      // Solo nombres de vista y cifras razonables: lo demás es basura, no un dato.
      if (/^[a-z]{3,20}$/.test(vista) && typeof y === 'number' && y > 0 && y <= MAXIMO)
        limpio[vista] = Math.round(y);
    }
    return limpio;
  } catch {
    return {};
  }
}

function guardar() {
  try {
    localStorage.setItem(CLAVE, JSON.stringify(porVista));
  } catch {
    /* Sin almacenamiento: se sigue sin recordar. */
  }
}

/** El elemento que se desplaza en la vista que se está mirando. */
export function contenedorDeScroll(): HTMLElement | null {
  const principal = document.getElementById('nb-principal');
  return principal?.querySelector<HTMLElement>('.nb-lienzo') ?? principal;
}

/** La vista que se está mirando, o `null` si no se recuerda su desplazamiento. */
let actual: string | null = null;
let escuchando = false;
let pendiente: ReturnType<typeof setTimeout> | undefined;
let cuadro = 0;

function alDesplazar(e: Event) {
  const el = contenedorDeScroll();
  if (!actual || !el || e.target !== el) return;
  porVista[actual] = el.scrollTop;
  clearTimeout(pendiente);
  pendiente = setTimeout(guardar, 400);
}

/**
 * Se llama al cambiar de vista: apunta cuál es y la lleva a donde se dejó. El
 * contenido llega después (la biblioteca pide su página), así que se reintenta
 * unos fotogramas hasta que haya sitio.
 */
export function mostrarVista(vista: string | null): void {
  if (!escuchando) {
    document.addEventListener('scroll', alDesplazar, { capture: true, passive: true });
    escuchando = true;
  }
  actual = vista;
  cancelAnimationFrame(cuadro);
  if (!vista) return;
  const objetivo = porVista[vista] ?? 0;
  let intentos = 0;
  const colocar = () => {
    const el = contenedorDeScroll();
    if (!el || actual !== vista) return;
    if (objetivo <= 0 || el.scrollHeight - el.clientHeight >= objetivo || intentos >= 60) {
      el.scrollTop = objetivo;
      return;
    }
    intentos += 1;
    cuadro = requestAnimationFrame(colocar);
  };
  cuadro = requestAnimationFrame(colocar);
}
