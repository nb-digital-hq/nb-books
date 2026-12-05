/** Textos de acceso y permisos locales de NB Hub, cargados bajo demanda. */

import type { Idioma } from '../diccionario';

const es = {
  titulo: 'Acceso de NB Hub',
  descripcion: 'Autorizaciones recordadas para la frecuencia de tus copias de seguridad.',
  solicitud: 'Permitir acceso desde NB Hub',
  alcance: (cambiar: boolean, observar: boolean) =>
    `La solicitud local permite consultar la frecuencia${cambiar ? ', cambiarla' : ''}${observar ? ' y recibir sus cambios' : ''}. NB Books recordará este permiso en este equipo. Puedes revocarlo en Ajustes → NB Hub.`,
  permitir: 'Permitir y recordar',
  cancelar: 'Cancelar',
  recordadas: (n: number) =>
    n === 1 ? '1 autorización recordada' : `${n} autorizaciones recordadas`,
  ninguna: 'No hay autorizaciones recordadas.',
  revocadas: 'Hay autorizaciones revocadas. Esas identidades no pueden volver a conectarse.',
  revocar: 'Revocar autorizaciones recordadas',
  efectoRevocar: 'Las sesiones abiertas con estas autorizaciones se cerrarán.',
  permitirSolicitudes: 'Permitir solicitudes de nuevo',
  efectoPermitir: 'Volverá a pedir tu confirmación; esto no concede acceso.',
  noDisponible: 'No se pueden solicitar nuevas autorizaciones en esta sesión.',
  fallo: 'No se pudo confirmar el permiso de NB Hub.',
  trabajando: 'Guardando…'
};

export type TextosHub = typeof es;

const en: TextosHub = {
  titulo: 'NB Hub access',
  descripcion: 'Remembered authorisations for the frequency of your automatic backups.',
  solicitud: 'Allow access from NB Hub',
  alcance: (cambiar: boolean, observar: boolean) =>
    `The local request lets it read the frequency${cambiar ? ', change it' : ''}${observar ? ' and receive its changes' : ''}. NB Books will remember this permission on this computer. You can revoke it in Settings → NB Hub.`,
  permitir: 'Allow and remember',
  cancelar: 'Cancel',
  recordadas: (n: number) =>
    n === 1 ? '1 remembered authorisation' : `${n} remembered authorisations`,
  ninguna: 'There are no remembered authorisations.',
  revocadas: 'Some authorisations were revoked. Those identities cannot connect again.',
  revocar: 'Revoke remembered authorisations',
  efectoRevocar: 'Sessions opened with these authorisations will be closed.',
  permitirSolicitudes: 'Allow requests again',
  efectoPermitir: 'It will ask for your confirmation again; this does not grant access.',
  noDisponible: 'New authorisations cannot be requested in this session.',
  fallo: 'The NB Hub permission could not be confirmed.',
  trabajando: 'Saving…'
};

const pt: TextosHub = {
  titulo: 'Acesso do NB Hub',
  descripcion: 'Autorizações lembradas para a frequência das suas cópias de segurança.',
  solicitud: 'Permitir acesso pelo NB Hub',
  alcance: (cambiar: boolean, observar: boolean) =>
    `A solicitação local permite consultar a frequência${cambiar ? ', alterá-la' : ''}${observar ? ' e receber suas mudanças' : ''}. O NB Books vai lembrar esta permissão neste computador. Você pode revogá-la em Definições → NB Hub.`,
  permitir: 'Permitir e lembrar',
  cancelar: 'Cancelar',
  recordadas: (n: number) => (n === 1 ? '1 autorização lembrada' : `${n} autorizações lembradas`),
  ninguna: 'Não há autorizações lembradas.',
  revocadas: 'Há autorizações revogadas. Essas identidades não podem ligar-se novamente.',
  revocar: 'Revogar autorizações lembradas',
  efectoRevocar: 'As sessões abertas com estas autorizações serão fechadas.',
  permitirSolicitudes: 'Permitir solicitações novamente',
  efectoPermitir: 'Voltará a pedir a sua confirmação; isto não concede acesso.',
  noDisponible: 'Não é possível solicitar novas autorizações nesta sessão.',
  fallo: 'Não foi possível confirmar a permissão do NB Hub.',
  trabajando: 'A guardar…'
};

export const TEXTOS_HUB: Record<Idioma, TextosHub> = { es, en, pt };
