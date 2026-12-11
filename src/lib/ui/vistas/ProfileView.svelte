<script lang="ts">
  import { onMount, tick } from 'svelte';
  import type { Lectura, Setting } from '$lib/bindings';
  import { readingStats } from '$core/ipc';
  import { elegirFotoPerfil, perfilFoto, quitarFotoPerfil } from '$core/ipc/perfil';
  import { idioma, mensajeDeError } from '$lib/i18n';
  import { TEXTOS_DE_PERFIL } from '$lib/i18n/locales/perfil';
  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import Spinner from '../Spinner.svelte';
  import { notificar } from '../avisos.svelte';

  let {
    preferencias,
    alCambiarNombre,
    alAbrirBiblioteca
  }: {
    preferencias: readonly Setting[];
    alCambiarNombre: (nombre: string) => void | Promise<void>;
    alAbrirBiblioteca: () => void;
  } = $props();
  const t = $derived(TEXTOS_DE_PERFIL[idioma()]);
  const nombre = $derived(String(preferencias.find((p) => p.key === 'profile_name')?.value ?? ''));
  const numeros = $derived(new Intl.NumberFormat(idioma()));
  let editando = $state(false);
  let botonNombre: HTMLButtonElement | undefined = $state();
  let nuevoNombre = $state('');
  let foto = $state<string | null>(null);
  let actividad = $state<Lectura | null>(null);
  const cifras = $derived(
    actividad
      ? ([
          [t.documentos, actividad.documents, 'biblioteca'],
          [t.enCurso, actividad.inProgress, 'lector'],
          [t.hoy, actividad.minutesToday, 'reloj'],
          [t.semana, actividad.minutesWeek, 'reloj']
        ] as const)
      : []
  );
  let fallo = $state(false);
  let ocupada = $state(false);
  let vigente = true;

  async function actualizar() {
    fallo = false;
    try {
      const datos = await readingStats();
      if (vigente) actividad = datos;
    } catch {
      if (vigente) fallo = true;
    }
  }
  async function cargarFoto() {
    const bytes = await perfilFoto();
    if (!vigente) return;
    if (foto) URL.revokeObjectURL(foto);
    foto = bytes
      ? URL.createObjectURL(new Blob([new Uint8Array(bytes)], { type: 'image/jpeg' }))
      : null;
  }
  async function cambiarFoto(quitar = false) {
    if (ocupada) return;
    ocupada = true;
    try {
      if (quitar) await quitarFotoPerfil();
      else if (!(await elegirFotoPerfil(t.cambiarFoto))) return;
      await cargarFoto();
    } catch (error) {
      notificar.error(mensajeDeError(error));
    } finally {
      ocupada = false;
    }
  }
  function guardarNombre() {
    if (!editando) return;
    editando = false;
    const siguiente = nuevoNombre.trim();
    if (siguiente !== nombre) void alCambiarNombre(siguiente);
  }
  function enfocar(input: HTMLInputElement) {
    input.focus();
    input.select();
  }
  async function terminarConTecla(evento: KeyboardEvent) {
    if (evento.key !== 'Enter' && evento.key !== 'Escape') return;
    evento.preventDefault();
    evento.stopPropagation();
    if (evento.key === 'Enter') guardarNombre();
    else editando = false;
    await tick();
    botonNombre?.focus();
  }
  onMount(() => {
    void actualizar();
    void cargarFoto().catch((error) => notificar.error(mensajeDeError(error)));
    return () => {
      vigente = false;
      if (foto) URL.revokeObjectURL(foto);
    };
  });
</script>

<section class="nb-perfil" aria-label={t.region}>
  <header class="nb-perfil-identidad">
    <button
      type="button"
      class="nb-perfil-foto"
      aria-label={t.cambiarFoto}
      disabled={ocupada}
      onclick={() => void cambiarFoto()}
    >
      {#if foto}<img src={foto} alt="" draggable="false" />
      {:else}<Icon nombre="autor" tamano={48} />{/if}
    </button>
    <div class="nb-perfil-datos">
      <p class="nb-perfil-rotulo">{t.region}</p>
      {#if editando}
        <input
          class="nb-perfil-nombre"
          aria-label={t.nombre}
          maxlength="60"
          bind:value={nuevoNombre}
          use:enfocar
          onblur={guardarNombre}
          onkeydown={terminarConTecla}
        />
      {:else}
        <h1 aria-label={nombre || t.identidad}>
          <button
            bind:this={botonNombre}
            type="button"
            class="nb-perfil-nombre"
            aria-label={t.cambiarNombre}
            onclick={() => {
              nuevoNombre = nombre;
              editando = true;
            }}
          >
            {nombre || t.identidad}<Icon nombre="editar" tamano={22} />
          </button>
        </h1>
      {/if}
      <p class="nb-perfil-descripcion">{t.descripcion}</p>
      <div class="nb-perfil-acciones">
        <Button variante="primario" onclick={alAbrirBiblioteca}>{t.biblioteca}</Button>
        {#if foto}<Button deshabilitado={ocupada} onclick={() => void cambiarFoto(true)}
            >{t.quitarFoto}</Button
          >{/if}
      </div>
    </div>
  </header>
  <h2>{t.actividad}</h2>
  {#if fallo}
    <p role="alert">{t.error}</p>
    <div><Button onclick={() => void actualizar()}>{t.actualizar}</Button></div>
  {:else if !actividad}<Spinner etiqueta={t.actividad} />
  {:else}
    <dl class="nb-perfil-cifras">
      {#each cifras as [etiqueta, valor, icono] (etiqueta)}
        <div>
          <dt>{etiqueta}<Icon nombre={icono} tamano={16} /></dt>
          <dd>{numeros.format(valor)}</dd>
        </div>
      {/each}
    </dl>
    {#if actividad.minutesWeek === 0}<p class="nb-perfil-descripcion">{t.sinActividad}</p>{/if}
  {/if}
</section>

<style>
  .nb-perfil {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-3);
    padding: var(--nb-space-2) var(--nb-space-5) var(--nb-space-6);
  }
  .nb-perfil-identidad {
    display: flex;
    align-items: center;
    gap: var(--nb-space-5);
    margin: calc(-1 * var(--nb-space-2)) calc(-1 * var(--nb-space-5)) 0;
    padding: var(--nb-space-5);
    background: linear-gradient(
      180deg,
      color-mix(in srgb, var(--m3c-primary-container) 75%, var(--m3c-surface-container-low)),
      var(--m3c-surface-container-low)
    );
    color: var(--m3c-on-surface);
  }
  .nb-perfil-foto {
    display: grid;
    place-items: center;
    flex: 0 0 auto;
    width: 8rem;
    height: 8rem;
    padding: 0;
    overflow: hidden;
    border: 3px solid var(--m3c-primary);
    border-radius: var(--nb-radius-full);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-primary);
    cursor: pointer;
  }
  .nb-perfil-foto img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nb-perfil-datos {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-3);
    min-width: 0;
  }
  .nb-perfil-rotulo {
    margin: 0;
    font-size: var(--nb-text-xs);
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.08em;
  }
  .nb-perfil h1,
  .nb-perfil h2 {
    margin: 0;
  }
  .nb-perfil-nombre {
    display: inline-flex;
    align-items: center;
    gap: var(--nb-space-3);
    max-width: 100%;
    padding: 0;
    border: none;
    background: transparent;
    color: inherit;
    font: inherit;
    font-size: clamp(var(--nb-text-2xl), 4vw, var(--nb-text-display));
    line-height: 1.05;
    font-weight: 600;
    overflow-wrap: anywhere;
    cursor: pointer;
  }
  .nb-perfil-descripcion {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-sm);
  }
  .nb-perfil-acciones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-2);
  }
  .nb-perfil h2 {
    font-size: var(--nb-text-xl);
    font-weight: 600;
  }
  .nb-perfil-cifras {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--nb-space-3);
    margin: 0;
  }
  .nb-perfil-cifras div {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-3);
    padding: var(--nb-space-4);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-low);
    box-shadow: var(--nb-sombra-tarjeta);
  }
  .nb-perfil-cifras dt {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-2);
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-sm);
  }
  .nb-perfil-cifras dd {
    margin: 0;
    font-size: var(--nb-text-xl);
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }
  :global([data-clase='compacto']) .nb-perfil-identidad {
    flex-direction: column;
    align-items: flex-start;
  }
  :global([data-clase='compacto']) .nb-perfil-cifras,
  :global([data-clase='medio']) .nb-perfil-cifras {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
</style>
