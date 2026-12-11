/**
 * Comportamiento de escritorio nativo para NB Books.
 *
 * Bloquea el menú contextual web y el arrastre nativo de imágenes/enlaces fuera
 * de campos editables o áreas explícitamente seleccionables (como el texto del
 * libro en el lector o bloques con `.nb-selectable` / `data-seleccionable="true"`).
 */

const SELECTOR_PERMITIDO =
  "input, textarea, [contenteditable='true'], [data-seleccionable='true'], .nb-selectable";

export function bloquearMenuWeb(evento: MouseEvent): void {
  if (evento.defaultPrevented) return;
  if (!(evento.target instanceof Element) || !evento.target.closest(SELECTOR_PERMITIDO)) {
    evento.preventDefault();
  }
}

export function bloquearArrastreWeb(evento: DragEvent): void {
  if (evento.target instanceof Element && evento.target.closest('[draggable="true"]')) {
    return;
  }
  evento.preventDefault();
}

export function protegerEscritorio(): () => void {
  window.addEventListener('contextmenu', bloquearMenuWeb);
  window.addEventListener('dragstart', bloquearArrastreWeb);
  return () => {
    window.removeEventListener('contextmenu', bloquearMenuWeb);
    window.removeEventListener('dragstart', bloquearArrastreWeb);
  };
}
