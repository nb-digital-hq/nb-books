/** Escucha diferida de solicitudes locales de NB Hub sin cargar el arranque. */

import { escucharEvento, estadoEnlaceHub } from './ipc/hub';

export async function iniciarSolicitudHub(mostrar: () => void): Promise<() => void> {
  let activo = true;
  let mostrado = false;
  const comprobar = async () => {
    if (!activo || mostrado) return;
    const estado = await estadoEnlaceHub();
    if (activo && estado.pendiente && !mostrado) {
      mostrado = true;
      mostrar();
    }
  };
  const soltar = await escucharEvento<void>('hub:cambio', () => {
    void comprobar().catch(() => {});
  });
  void comprobar().catch(() => {});
  return () => {
    activo = false;
    soltar();
  };
}
