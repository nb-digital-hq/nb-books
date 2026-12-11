import { tick } from 'svelte';

/**
 * Calcula la posición de un menú flotante en capa superior con volteo vertical
 * automático y acotación estricta contra los límites del viewport.
 */
export function popupPosition(
  anchor: { left: number; right: number; top: number; bottom: number; width: number },
  naturalWidth: number,
  naturalHeight: number,
  viewportWidth: number,
  viewportHeight: number,
  alineacion: 'izquierda' | 'derecha' = 'izquierda'
) {
  const margin = 8;
  const gap = 4;
  const width = Math.max(
    0,
    Math.min(Math.max(anchor.width, naturalWidth, 176), viewportWidth - margin * 2)
  );
  const below = Math.max(0, viewportHeight - margin - anchor.bottom - gap);
  const above = Math.max(0, anchor.top - margin - gap);
  const upwards = below < Math.min(naturalHeight, 320) && above > below;
  const height = Math.min(
    naturalHeight,
    320,
    Math.max(0, viewportHeight - margin * 2),
    upwards ? above : below
  );
  const idealLeft = alineacion === 'derecha' ? anchor.right - width : anchor.left;
  const left = Math.max(margin, Math.min(idealLeft, viewportWidth - margin - width));
  const top = Math.max(
    margin,
    Math.min(
      upwards ? anchor.top - gap - height : anchor.bottom + gap,
      viewportHeight - margin - height
    )
  );
  return { left, top, width, height };
}

export interface PopupOpciones {
  ancla: () => HTMLElement | null | undefined;
  alineacion?: () => 'izquierda' | 'derecha';
}

/**
 * Portal en capa superior nativa (`popover="auto"`): escapa de `overflow`,
 * `transform` y `contain` de cualquier ancestro y nunca queda recortado.
 */
export function popup(
  node: HTMLElement,
  entrada: (() => HTMLElement | null | undefined) | PopupOpciones
) {
  const obtenerAncla = typeof entrada === 'function' ? entrada : entrada.ancla;
  const obtenerAlineacion =
    typeof entrada === 'function'
      ? () => 'izquierda' as const
      : (entrada.alineacion ?? (() => 'izquierda' as const));
  let vivo = true;

  const opciones = () => [...node.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')];
  const abierto = () => {
    try {
      return node.matches(':popover-open');
    } catch {
      return false;
    }
  };
  const cerrar = () => {
    if (abierto() && typeof node.hidePopover === 'function') {
      node.hidePopover();
    }
  };

  const colocar = async () => {
    await tick();
    const boton = obtenerAncla();
    if (!vivo || !boton || !abierto()) return;
    const interior = node.firstElementChild as HTMLElement | null;
    if (!interior) return;
    node.style.width = '';
    node.style.maxHeight = '';
    interior.style.maxHeight = '';

    const p = popupPosition(
      boton.getBoundingClientRect(),
      Math.max(node.scrollWidth, interior.scrollWidth),
      Math.max(node.scrollHeight, interior.scrollHeight),
      window.innerWidth,
      window.innerHeight,
      obtenerAlineacion()
    );
    Object.assign(node.style, {
      left: `${p.left}px`,
      top: `${p.top}px`,
      right: 'auto',
      bottom: 'auto',
      width: `${p.width}px`,
      maxHeight: `${p.height}px`,
      overflowY: 'auto'
    });
    interior.style.maxHeight = `${p.height}px`;
    interior.style.minWidth = '0';
    interior.style.maxWidth = '100%';
    if (!node.contains(document.activeElement)) {
      (node.querySelector<HTMLButtonElement>('[aria-selected="true"]') ?? opciones()[0])?.focus();
    }
  };

  const teclado = (e: KeyboardEvent) => {
    if (e.key === 'Escape') {
      e.preventDefault();
      cerrar();
      obtenerAncla()?.focus();
      return;
    }
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(e.key)) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    const lista = opciones();
    if (lista.length === 0) return;
    const i = lista.indexOf(document.activeElement as HTMLButtonElement);
    const siguiente =
      e.key === 'Home'
        ? 0
        : e.key === 'End'
          ? lista.length - 1
          : (i + (e.key === 'ArrowDown' ? 1 : -1) + lista.length) % lista.length;
    lista[siguiente]?.focus();
  };

  const observador = new MutationObserver(() => {
    void colocar();
  });
  observador.observe(node, { childList: true, subtree: true, characterData: true });
  node.addEventListener('toggle', colocar);
  node.addEventListener('keydown', teclado, true);
  window.addEventListener('resize', cerrar);

  return {
    destroy() {
      vivo = false;
      observador.disconnect();
      node.removeEventListener('toggle', colocar);
      node.removeEventListener('keydown', teclado, true);
      window.removeEventListener('resize', cerrar);
    }
  };
}
