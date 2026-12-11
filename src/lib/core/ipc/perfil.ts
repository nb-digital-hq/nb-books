/** Identidad local de Books. Solo este módulo accede al diálogo y al puente. */
import { open } from '@tauri-apps/plugin-dialog';
import { call } from './index';

export function perfilFoto(): Promise<number[] | null> {
  return call<number[] | null>('perfil_foto');
}

export async function elegirFotoPerfil(titulo: string): Promise<boolean> {
  const elegido = await open({
    directory: false,
    multiple: false,
    title: titulo,
    filters: [{ name: 'JPEG / PNG', extensions: ['jpg', 'jpeg', 'png'] }]
  });
  const path = Array.isArray(elegido) ? elegido[0] : elegido;
  if (!path) return false;
  await call<void>('perfil_guardar_foto', { path });
  return true;
}

export function quitarFotoPerfil(): Promise<void> {
  return call<void>('perfil_quitar_foto');
}
