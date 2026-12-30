/**
 * Llevar al narrador a otra esquina con el ratón o el dedo.
 *
 * Es el atajo, no la única vía: las cuatro esquinas se eligen también con el teclado en sus
 * opciones, y por eso el narrador en sí no recibe el foco. Es un adorno de la voz, y quien
 * lee con el tabulador no tiene por qué pasar por él.
 */
import type { Attachment } from 'svelte/attachments';

import type { Escenario } from './aspecto';

/** `alSoltar` recibe la esquina más cercana, o nada si no se llegó a mover. */
export function arrastrable(
  marco: () => HTMLElement | null,
  alSoltar: (esquina: Escenario['esquina']) => void
): Attachment<HTMLElement> {
  return (quien) => {
    let desde: { x: number; y: number } | null = null;

    const dejar = () => {
      desde = null;
      quien.style.translate = '';
      delete quien.dataset.arrastrando;
    };
    const coger = (e: PointerEvent) => {
      if (e.button !== 0) return;
      e.preventDefault();
      quien.setPointerCapture(e.pointerId);
      desde = { x: e.clientX, y: e.clientY };
    };
    const mover = (e: PointerEvent) => {
      if (!desde) return;
      const [dx, dy] = [e.clientX - desde.x, e.clientY - desde.y];
      // Un clic con el pulso flojo no es llevarlo a otra parte.
      if (!quien.dataset.arrastrando && Math.hypot(dx, dy) < 8) return;
      quien.dataset.arrastrando = 'true';
      quien.style.translate = `${dx}px ${dy}px`;
    };
    const soltar = () => {
      if (!desde) return;
      const movido = quien.dataset.arrastrando === 'true';
      const [q, m] = [quien.getBoundingClientRect(), marco()?.getBoundingClientRect()];
      dejar();
      if (!movido || !m) return;
      const alto = q.top + q.height / 2 < m.top + m.height / 2 ? 'arriba' : 'abajo';
      const lado = q.left + q.width / 2 < m.left + m.width / 2 ? 'izquierda' : 'derecha';
      alSoltar(`${alto}-${lado}`);
    };

    quien.addEventListener('pointerdown', coger);
    quien.addEventListener('pointermove', mover);
    quien.addEventListener('pointerup', soltar);
    quien.addEventListener('pointercancel', dejar);
    return () => {
      dejar();
      quien.removeEventListener('pointerdown', coger);
      quien.removeEventListener('pointermove', mover);
      quien.removeEventListener('pointerup', soltar);
      quien.removeEventListener('pointercancel', dejar);
    };
  };
}
