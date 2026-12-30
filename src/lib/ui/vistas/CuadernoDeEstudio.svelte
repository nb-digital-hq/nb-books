<!--
  @component
  Las tarjetas, las preguntas y los conceptos guardados, en Estudio.

  Contrato: ADR-013 —la IA no es un destino: aparece dentro del Lector, de la
  Búsqueda y del Estudio— y docs/architecture/ai/philosophy.md, regla 4.

  Aquí se ven, se corrigen y se borran; **repasarlas es cosa de Hoy**, y de ningún
  otro sitio.

  **Todo lo generado dice que lo generó una máquina**, y quién, también después de
  editarlo: editar una tarjeta la hace más tuya, pero no la convierte en algo que
  se escribió a mano, y confundirlo es lo que la regla 4 prohíbe. Todo se puede
  editar y borrar, y cada fuente abre el libro en el fragmento del que salió.

  Llama al puente desde aquí por lo mismo que `PrepararSignificado`: Estudio se
  carga a demanda, y la carcasa, que está en el paquete de arranque, no tiene por
  qué cargar con esto.
-->
<script lang="ts">
  import {
    concepts as listarConceptos,
    deleteConcept,
    deleteStudyCard,
    editConcept,
    editStudyCard,
    studyCards
  } from '$core/ipc';
  import { idioma } from '$lib/i18n';
  import { mensajeDeError } from '$lib/i18n/errores';
  import { TEXTOS_DE_ESTUDIO } from '$lib/i18n/locales/estudio';
  import { TEXTOS_DE_PRACTICA } from '$lib/i18n/locales/practica';
  import type { Concept, ConceptKind, Locator, StudyCard } from '$lib/bindings';

  import '../estudio/entrada.css';
  import Button from '../Button.svelte';
  import Field from '../Field.svelte';
  import Select from '../Select.svelte';
  import EmptyState from './EmptyState.svelte';
  import Seccion from './Seccion.svelte';

  interface Props {
    vista: 'tarjetas' | 'conceptos';
    /** Abrir el libro en una fuente. */
    alAbrirFuente: (fileId: string, locator: Locator) => void;
    /** Cambió cuántas hay. */
    alCambiar?: () => void;
  }

  let { vista, alAbrirFuente, alCambiar }: Props = $props();

  const t = $derived(TEXTOS_DE_ESTUDIO[idioma()] as Record<string, string>);
  const texto = (clave: string): string => t[clave] ?? clave;

  /** Cuántas se piden de cada vez. */
  const PAGINA = 50;
  const TIPOS: ConceptKind[] = ['persona', 'lugar', 'obra', 'organizacion', 'fecha', 'concepto'];

  let tarjetas = $state<StudyCard[]>([]);
  let conceptos = $state<Concept[]>([]);
  let hayMas = $state(false);
  let fallo = $state<string | null>(null);

  let editando = $state<string | null>(null);
  let borrador = $state<{
    front: string;
    back: string;
    options: string[] | null;
    correct: number | null;
    kind: ConceptKind;
  } | null>(null);

  async function cargar(desde = 0) {
    try {
      if (vista === 'tarjetas') {
        const nuevas = await studyCards(null, PAGINA, desde);
        tarjetas = desde === 0 ? nuevas : [...tarjetas, ...nuevas];
        hayMas = nuevas.length === PAGINA;
      } else {
        const nuevos = await listarConceptos(null, PAGINA, desde);
        conceptos = desde === 0 ? nuevos : [...conceptos, ...nuevos];
        hayMas = nuevos.length === PAGINA;
      }
      fallo = null;
    } catch (e) {
      fallo = mensajeDeError(e);
    }
  }

  $effect(() => {
    void vista;
    editando = null;
    void cargar();
  });

  async function hacer(accion: () => Promise<void>) {
    try {
      await accion();
      editando = null;
      await cargar();
      alCambiar?.();
    } catch (e) {
      fallo = mensajeDeError(e);
    }
  }

  function editarTarjeta(tarjeta: StudyCard) {
    editando = tarjeta.id;
    borrador = {
      front: tarjeta.front,
      back: tarjeta.back,
      options: tarjeta.options ? [...tarjeta.options] : null,
      correct: tarjeta.correct,
      kind: 'concepto'
    };
  }

  function editarConcepto(concepto: Concept) {
    editando = concepto.id;
    borrador = {
      front: concepto.name,
      back: concepto.description,
      options: null,
      correct: null,
      kind: concepto.kind
    };
  }
</script>

{#snippet procedencia(provider: string, editada: string | null, titulo: string)}
  <p class="nb-cuaderno-marca">
    {#if provider === 'propia'}
      {TEXTOS_DE_PRACTICA[idioma()].propia}
    {:else}
      {texto('generado')}
      {t[`proveedor-${provider}`] ?? provider}
    {/if} · <span class="nb-cuaderno-libro">{titulo}</span>
    {#if editada && provider !== 'propia'}· {texto('editada')}{/if}
  </p>
{/snippet}

{#snippet fuentes(fileId: string | null, lista: Locator[], propia: boolean)}
  {#if lista.length === 0 && propia}
    <!-- La escribió la persona: no hay nada que verificar. -->
    <span></span>
  {:else if lista.length === 0}
    <span class="nb-cuaderno-sin-cita" title={texto('noVerificableAyuda')}
      >{texto('noVerificable')}</span
    >
  {:else if fileId}
    {@const archivo = fileId}
    <span class="nb-cuaderno-fuentes">
      {#each lista as locator, i (i)}
        <button
          type="button"
          class="nb-cuaderno-fuente"
          aria-label="{texto('abrirFuente')} {i + 1}"
          onclick={() => alAbrirFuente(archivo, locator)}>{texto('fuente')} {i + 1}</button
        >
      {/each}
    </span>
  {:else}
    <span class="nb-cuaderno-texto">{texto('sinCopia')}</span>
  {/if}
{/snippet}

<Seccion titulo={vista === 'tarjetas' ? texto('vistaTarjetas') : texto('vistaConceptos')}>
  {#if fallo}
    <p class="nb-cuaderno-fallo" role="alert">{fallo}</p>
  {/if}

  {#if vista === 'tarjetas'}
    {#if tarjetas.length === 0}
      <EmptyState icono="estudio" mensaje={texto('sinTarjetas')} />
    {:else}
      <ul class="nb-cuaderno-lista">
        {#each tarjetas as tarjeta (tarjeta.id)}
          <li class="nb-cuaderno-tarjeta">
            {#if editando === tarjeta.id && borrador}
              {@const b = borrador}
              <Field etiqueta={tarjeta.options ? texto('enunciado') : texto('pregunta')}>
                {#snippet children({ id })}
                  <textarea {id} class="nb-entrada" rows="2" bind:value={b.front}></textarea>
                {/snippet}
              </Field>
              {#if b.options}
                {@const opciones = b.options}
                {#each opciones as _, j (j)}
                  <Field etiqueta="{texto('opcion')} {j + 1}">
                    {#snippet children({ id })}
                      <input {id} class="nb-entrada" type="text" bind:value={opciones[j]} />
                    {/snippet}
                  </Field>
                {/each}
                <Select
                  etiqueta={texto('correcta')}
                  valor={String(b.correct ?? 0)}
                  opciones={opciones.map(
                    (_, j) => [String(j), `${texto('opcion')} ${j + 1}`] as const
                  )}
                  alCambiar={(valor) => (b.correct = Number(valor))}
                />
              {/if}
              <Field etiqueta={tarjeta.options ? texto('explicacion') : texto('respuesta')}>
                {#snippet children({ id })}
                  <textarea {id} class="nb-entrada" rows="2" bind:value={b.back}></textarea>
                {/snippet}
              </Field>
              <div class="nb-cuaderno-acciones">
                <Button
                  variante="primario"
                  onclick={() =>
                    void hacer(() =>
                      editStudyCard(tarjeta.id, {
                        front: b.front,
                        back: b.back,
                        options: b.options,
                        correct: b.options ? b.correct : null
                      })
                    )}>{texto('guardar')}</Button
                >
                <Button onclick={() => (editando = null)}>{texto('cancelar')}</Button>
              </div>
            {:else}
              <div class="nb-cuaderno-cabecera">
                <p class="nb-cuaderno-anverso">{tarjeta.front}</p>
                <span class="nb-cuaderno-progreso-repaso">
                  {#if tarjeta.repetitions > 0}
                    {texto('intervaloActual')}: {tarjeta.intervalDays}d
                  {:else}
                    {texto('nueva')}
                  {/if}
                </span>
              </div>
              {#if tarjeta.options}
                <ol class="nb-cuaderno-lista-opciones">
                  {#each tarjeta.options as opcion, j (j)}
                    <li data-correcta={j === tarjeta.correct}>
                      {opcion}
                      {#if j === tarjeta.correct}
                        <span class="nb-cuaderno-clase">{texto('correcta')}</span>
                      {/if}
                    </li>
                  {/each}
                </ol>
              {/if}
              {#if tarjeta.back}<p class="nb-cuaderno-reverso">{tarjeta.back}</p>{/if}
              {@render procedencia(tarjeta.provider, tarjeta.editedAt, tarjeta.title)}
              <div class="nb-cuaderno-pie">
                {@render fuentes(tarjeta.fileId, tarjeta.sources, tarjeta.provider === 'propia')}
                <span class="nb-cuaderno-acciones">
                  <Button onclick={() => editarTarjeta(tarjeta)}>{texto('editar')}</Button>
                  <Button
                    variante="contorno"
                    onclick={() => void hacer(() => deleteStudyCard(tarjeta.id))}
                    >{texto('borrar')}</Button
                  >
                </span>
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  {:else if conceptos.length === 0}
    <EmptyState icono="ia" mensaje={texto('sinConceptos')} />
  {:else}
    <ul class="nb-cuaderno-lista">
      {#each conceptos as concepto (concepto.id)}
        <li class="nb-cuaderno-tarjeta">
          {#if editando === concepto.id && borrador}
            {@const b = borrador}
            <Field etiqueta={texto('nombre')}>
              {#snippet children({ id })}
                <input {id} class="nb-entrada" type="text" bind:value={b.front} />
              {/snippet}
            </Field>
            <Select
              etiqueta={texto('clase')}
              valor={b.kind}
              opciones={TIPOS.map((tipo) => [tipo, texto(`tipo-${tipo}`)] as const)}
              alCambiar={(valor) => (b.kind = valor as ConceptKind)}
            />
            <Field etiqueta={texto('descripcion')}>
              {#snippet children({ id })}
                <textarea {id} class="nb-entrada" rows="2" bind:value={b.back}></textarea>
              {/snippet}
            </Field>
            <div class="nb-cuaderno-acciones">
              <Button
                variante="primario"
                onclick={() => void hacer(() => editConcept(concepto.id, b.front, b.kind, b.back))}
                >{texto('guardar')}</Button
              >
              <Button onclick={() => (editando = null)}>{texto('cancelar')}</Button>
            </div>
          {:else}
            <p class="nb-cuaderno-anverso">
              {concepto.name}
              <span class="nb-cuaderno-clase">{texto(`tipo-${concepto.kind}`)}</span>
            </p>
            {#if concepto.description}
              <p class="nb-cuaderno-reverso">{concepto.description}</p>
            {/if}
            {#if concepto.otherEditions > 0}
              <p class="nb-cuaderno-texto">
                {texto('enOtrosLibros')}
                {concepto.otherEditions}
              </p>
            {/if}
            {@render procedencia(concepto.provider, concepto.editedAt, concepto.title)}
            <div class="nb-cuaderno-pie">
              {@render fuentes(concepto.fileId, concepto.sources, false)}
              <span class="nb-cuaderno-acciones">
                <Button onclick={() => editarConcepto(concepto)}>{texto('editar')}</Button>
                <Button
                  variante="contorno"
                  onclick={() => void hacer(() => deleteConcept(concepto.id))}
                  >{texto('borrar')}</Button
                >
              </span>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}

  {#if hayMas}
    <Button onclick={() => void cargar(vista === 'tarjetas' ? tarjetas.length : conceptos.length)}
      >{texto('cargarMas')}</Button
    >
  {/if}
</Seccion>

<style>
  .nb-cuaderno-lista {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-cuaderno-tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-2);
    padding: var(--nb-space-4);
    border-radius: var(--nb-radius-lg);
    background: var(--m3c-surface-container-low);
  }

  .nb-cuaderno-cabecera {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: var(--nb-space-2);
  }

  .nb-cuaderno-progreso-repaso {
    font-size: var(--nb-text-xs);
    color: var(--m3c-outline);
    white-space: nowrap;
  }

  .nb-cuaderno-anverso {
    margin: 0;
    color: var(--m3c-on-surface);
    font-size: var(--nb-text-md);
    font-weight: 600;
    line-height: 1.4;
    white-space: pre-wrap;
  }

  .nb-cuaderno-reverso,
  .nb-cuaderno-texto,
  .nb-cuaderno-marca {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-sm);
    line-height: 1.5;
    white-space: pre-wrap;
  }

  .nb-cuaderno-reverso {
    color: var(--m3c-on-surface);
  }

  .nb-cuaderno-marca {
    font-size: var(--nb-text-xs);
  }

  .nb-cuaderno-libro {
    font-style: italic;
  }

  .nb-cuaderno-clase {
    margin-inline-start: var(--nb-space-2);
    padding: 0 var(--nb-space-2);
    border-radius: var(--nb-radius-full);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-size: var(--nb-text-xs);
    font-weight: 400;
  }

  .nb-cuaderno-lista-opciones {
    display: grid;
    gap: var(--nb-space-1);
    margin: 0;
    padding-inline-start: var(--nb-space-5);
    font-size: var(--nb-text-sm);
    line-height: 1.5;
    color: var(--m3c-on-surface-variant);
  }

  .nb-cuaderno-lista-opciones li[data-correcta='true'] {
    font-weight: 600;
    color: var(--m3c-on-surface);
  }

  .nb-cuaderno-acciones,
  .nb-cuaderno-pie,
  .nb-cuaderno-fuentes {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--nb-space-2);
  }

  .nb-cuaderno-pie {
    justify-content: space-between;
  }

  .nb-cuaderno-fuente {
    padding: 0 var(--nb-space-2);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radio-control);
    background: transparent;
    color: var(--m3c-primary);
    font: inherit;
    font-size: var(--nb-text-xs);
    cursor: pointer;
  }

  .nb-cuaderno-sin-cita {
    padding: 0 var(--nb-space-2);
    border-radius: var(--nb-radius-full);
    background: var(--m3c-error-container);
    color: var(--m3c-on-error-container);
    font-size: var(--nb-text-xs);
  }

  .nb-cuaderno-fallo {
    margin: 0;
    color: var(--m3c-error);
    font-size: var(--nb-text-sm);
  }
</style>
