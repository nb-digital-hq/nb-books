<!--
  @component
  Escribir una tarjeta a mano: pregunta y respuesta, o una pregunta con opciones.
-->
<script lang="ts">
  import { onMount } from 'svelte';

  import { browseLibrary, createStudyCard } from '$core/ipc';
  import { type FalloDeTarjeta, revisar } from '$lib/estudio/sesion';
  import type { Locator } from '$lib/bindings';
  import { idioma } from '$lib/i18n';
  import { mensajeDeError } from '$lib/i18n/errores';
  import { TEXTOS_DE_PRACTICA } from '$lib/i18n/locales/practica';

  import { notificar } from '../avisos.svelte';
  import './entrada.css';
  import Button from '../Button.svelte';
  import Dialogo from '../Dialogo.svelte';
  import Field from '../Field.svelte';
  import Select from '../Select.svelte';

  /** El pasaje desde el que se hace: su libro, su cita y dónde está. */
  export interface Pasaje {
    editionId: string;
    titulo: string;
    cita: string;
    locator: Locator;
  }

  interface Props {
    abierto: boolean;
    cerrar: () => void;
    alCrear: () => void;
    pasaje?: Pasaje | null;
  }

  let { abierto, cerrar, alCrear, pasaje = null }: Props = $props();

  const t = $derived(TEXTOS_DE_PRACTICA[idioma()]);

  /** Los últimos leídos: una tarjeta se escribe sobre algo que se acaba de leer. */
  const LIBROS = 60;

  let libros = $state.raw<ReadonlyArray<readonly [string, string]>>([]);
  let leidos = $state(false);
  let libro = $state('');
  let conOpciones = $state(false);
  let pregunta = $state('');
  let respuesta = $state('');
  let opciones = $state(['', '', '', '']);
  let correcta = $state(0);
  let falta = $state<FalloDeTarjeta | null>(null);
  let guardando = $state(false);
  let campo: HTMLTextAreaElement | undefined = $state();

  onMount(async () => {
    if (pasaje) {
      libros = [[pasaje.editionId, pasaje.titulo]];
      libro = pasaje.editionId;
      respuesta = pasaje.cita.slice(0, 600);
      leidos = true;
      return;
    }
    try {
      const pagina = await browseLibrary({
        sort: 'lastRead',
        ascending: false,
        filter: { kind: 'all' },
        offset: 0,
        limit: LIBROS
      });
      libros = pagina.items.map((o) => [o.editionId, o.title] as const);
      libro = libros[0]?.[0] ?? '';
    } catch (e) {
      notificar.error(mensajeDeError(e));
    } finally {
      leidos = true;
    }
  });

  $effect(() => {
    if (abierto) campo?.focus();
  });

  async function guardar(otra: boolean) {
    falta = revisar(pregunta, respuesta, conOpciones ? opciones : null, correcta);
    if (falta || guardando || !libro) return;
    guardando = true;
    try {
      const elegida = opciones[correcta] ?? '';
      const llenas = opciones.map((o) => o.trim()).filter(Boolean);
      await createStudyCard({
        editionId: libro,
        front: pregunta,
        back: respuesta,
        options: conOpciones ? llenas : null,
        correct: conOpciones ? llenas.indexOf(elegida.trim()) : null,
        source: pasaje?.locator ?? null
      });
      notificar.exito(t.creada);
      pregunta = '';
      respuesta = pasaje?.cita.slice(0, 600) ?? '';
      opciones = ['', '', '', ''];
      correcta = 0;
      alCrear();
      if (otra) campo?.focus();
      else cerrar();
    } catch (e) {
      notificar.error(mensajeDeError(e));
    } finally {
      guardando = false;
    }
  }
</script>

<Dialogo titulo={t.nuevaTarjeta} {abierto} {cerrar} etiquetaCerrar={t.cerrar}>
  {#if leidos && libros.length === 0}
    <p class="nb-crear-aviso">{t.sinLibros}</p>
  {:else}
    <form
      class="nb-crear"
      onsubmit={(e) => {
        e.preventDefault();
        void guardar(false);
      }}
    >
      <div class="nb-crear-fila">
        <Select
          etiqueta={t.libro}
          valor={libro}
          opciones={libros}
          alCambiar={(valor) => (libro = valor)}
        />
        <Select
          etiqueta={t.tipo}
          valor={conOpciones ? 'pregunta' : 'tarjeta'}
          opciones={[
            ['tarjeta', t.tipoTarjeta],
            ['pregunta', t.tipoPregunta]
          ]}
          alCambiar={(valor) => {
            conOpciones = valor === 'pregunta';
            falta = null;
          }}
        />
      </div>
      <Field etiqueta={t.pregunta}>
        {#snippet children({ id })}
          <textarea
            {id}
            bind:this={campo}
            class="nb-entrada"
            rows="2"
            maxlength="600"
            bind:value={pregunta}></textarea>
        {/snippet}
      </Field>
      {#if conOpciones}
        <fieldset class="nb-crear-opciones">
          <legend>{t.opcionales}</legend>
          {#each opciones as _, i (i)}
            <label class="nb-crear-opcion">
              <input
                type="radio"
                name="nb-correcta"
                value={i}
                bind:group={correcta}
                aria-label="{t.correcta}: {t.opcion.replace('{n}', `${i + 1}`)}"
                title={t.correcta}
              />
              <input
                class="nb-entrada"
                type="text"
                maxlength="600"
                aria-label={t.opcion.replace('{n}', `${i + 1}`)}
                placeholder={t.opcion.replace('{n}', `${i + 1}`)}
                bind:value={opciones[i]}
              />
            </label>
          {/each}
        </fieldset>
      {/if}
      <Field etiqueta={conOpciones ? t.explicacion : t.respuesta}>
        {#snippet children({ id })}
          <textarea {id} class="nb-entrada" rows="3" maxlength="600" bind:value={respuesta}
          ></textarea>
        {/snippet}
      </Field>
      {#if falta}<p class="nb-crear-falta" role="alert">{t[falta]}</p>{/if}
      <div class="nb-crear-acciones">
        <Button deshabilitado={guardando} onclick={() => void guardar(true)}
          >{t.guardarYOtra}</Button
        >
        <Button variante="primario" tipo="submit" deshabilitado={guardando}>{t.guardar}</Button>
      </div>
    </form>
  {/if}
</Dialogo>

<style>
  .nb-crear {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-4);
  }

  .nb-crear-fila,
  .nb-crear-acciones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-2);
  }

  .nb-crear-acciones {
    justify-content: flex-end;
  }

  .nb-crear-opciones {
    display: grid;
    gap: var(--nb-space-2);
    margin: 0;
    padding: 0;
    border: none;
  }

  .nb-crear-opciones legend,
  .nb-crear-aviso {
    margin: 0;
    padding: 0 0 var(--nb-space-2);
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
  }

  .nb-crear-opcion {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: var(--nb-space-3);
  }

  .nb-crear-opcion input[type='radio'] {
    width: 1.25rem;
    height: 1.25rem;
    margin: 0;
    border: 2px solid var(--m3c-outline);
    border-radius: var(--nb-radius-full);
    background: transparent;
    appearance: none;
    cursor: pointer;
  }

  .nb-crear-opcion input[type='radio']:checked {
    border: 6px solid var(--m3c-primary);
  }

  .nb-crear-falta {
    margin: 0;
    font-size: var(--nb-text-sm);
    color: var(--m3c-error);
  }
</style>
