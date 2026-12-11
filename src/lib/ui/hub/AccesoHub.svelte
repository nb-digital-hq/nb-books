<!--
  @component
  Estado y revocación del acceso local de NB Hub sobre la frecuencia de copias.
-->
<script lang="ts">
  import { onMount } from 'svelte';

  import {
    escucharEvento,
    type EstadoEnlaceHub,
    estadoEnlaceHub,
    permitirSolicitudesHub,
    revocarHub
  } from '$core/ipc/hub';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_HUB } from '$lib/i18n/locales/hub';

  import { notificar } from '../avisos.svelte';
  import Button from '../Button.svelte';
  import Seccion from '../vistas/Seccion.svelte';

  const t = $derived(TEXTOS_HUB[idioma()]);
  let estado = $state<EstadoEnlaceHub | null>(null);
  let ocupado = $state(false);
  let activo = false;
  let revision = 0;

  async function cargar() {
    const actual = ++revision;
    const siguiente = await estadoEnlaceHub();
    if (activo && actual === revision) estado = siguiente;
  }

  onMount(() => {
    activo = true;
    let soltar: (() => void) | undefined;
    void (async () => {
      soltar = await escucharEvento<void>('hub:cambio', () => {
        void cargar().catch(() => {});
      });
      if (!activo) {
        soltar();
        return;
      }
      await cargar();
    })().catch(() => {});
    return () => {
      activo = false;
      revision++;
      soltar?.();
    };
  });

  async function aplicar(permitir: boolean) {
    if (ocupado) return;
    ocupado = true;
    try {
      if (permitir) await permitirSolicitudesHub();
      else await revocarHub();
      await cargar();
    } catch {
      notificar.error(t.fallo);
    } finally {
      ocupado = false;
    }
  }
</script>

<Seccion titulo={t.titulo}>
  <p class="nb-ayuda">{t.descripcion}</p>
  {#if estado}
    {#if !estado.disponible}
      <p class="nb-ayuda">{t.noDisponible}</p>
    {/if}
    {#if estado.recordadas !== null}
      <p class="nb-ayuda" role="status">
        {estado.recordadas ? t.recordadas(estado.recordadas) : t.ninguna}
      </p>
    {/if}
    {#if (estado.recordadas ?? 0) > 0}
      <p class="nb-ayuda">{t.efectoRevocar}</p>
      <div class="nb-acciones-diagnostico">
        <Button deshabilitado={ocupado} onclick={() => void aplicar(false)}>
          {ocupado ? t.trabajando : t.revocar}
        </Button>
      </div>
    {/if}
    {#if (estado.revocadas ?? 0) > 0}
      <p class="nb-ayuda">{t.revocadas}</p>
      <p class="nb-ayuda">{t.efectoPermitir}</p>
      <div class="nb-acciones-diagnostico">
        <Button deshabilitado={ocupado} onclick={() => void aplicar(true)}>
          {ocupado ? t.trabajando : t.permitirSolicitudes}
        </Button>
      </div>
    {/if}
  {/if}
</Seccion>
