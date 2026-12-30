<!--
  @component
  Quién es quién en el libro: los nombres, por dónde salen y con quién se cruzan.
  Local y sin IA.

  **No destripa**: enseña lo que cuenta lo ya leído, y el libro entero solo si se pide
  aquí, cada vez. No distingue personas de lugares ni une nombres por su cuenta; eso
  lo hace quien lee, desde la ficha de cada uno.

  Una lista y una ficha, y no un grafo suelto: las líneas van al lado de los nombres,
  que así se leen enteros y se alcanzan con el teclado. El dibujo es siempre el mismo.

  Contrato: `src-tauri/lector/src/mundo.rs`, que dice qué hace y qué no.
-->
<script lang="ts">
  import { bookWorld, changeBookName, worldPassages } from '$core/ipc/lector';
  import { porcentajeLeido } from '$core/progreso';
  import type { BookWorld, Locator, NameChange, WorldPassage } from '$lib/bindings';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_DEL_MUNDO } from '$lib/i18n/locales/mundo';
  import { tick, untrack } from 'svelte';

  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import IconButton from '../IconButton.svelte';
  import Spinner from '../Spinner.svelte';
  import Switch from '../Switch.svelte';
  import { arcos, companiaDe, plano, senalar } from './mundo';

  interface Props {
    fileId: string;
    /** Por dónde va la lectura, de 0 a 1: al avanzar puede haber alguien nuevo. */
    posicion: number;
    alSaltar: (locator: Locator) => void;
  }

  let { fileId, posicion, alSaltar }: Props = $props();

  /** El alto de una fila y el hueco de las líneas, los mismos que en el estilo. */
  const ALTO = 48;
  const HUECO = 56;
  /** Cuántos pasajes contesta el motor como mucho (`MAXIMO_DE_PASAJES`). */
  const TOPE = 60;

  const t = $derived(TEXTOS_DEL_MUNDO[idioma()]);
  const cifra = $derived(new Intl.NumberFormat(idioma()));
  const enLista = $derived(new Intl.ListFormat(idioma(), { type: 'conjunction' }));

  let raiz: HTMLElement | undefined = $state();
  let mundo = $state.raw<BookWorld | null>(null);
  let entero = $state(false);
  let fallo = $state<'sin-texto' | 'otro' | null>(null);
  let noGuardado = $state(false);
  let filtro = $state('');
  /** El nombre abierto, y el otro con el que se cruza si se ha pedido. */
  let elegido = $state<string | null>(null);
  let conQuien = $state<string | null>(null);
  let pasajes = $state.raw<WorldPassage[] | null>(null);
  /** El nombre que se está uniendo a otro. */
  let uniendo = $state<string | null>(null);

  const indice = $derived(mundo?.names.findIndex((n) => n.name === elegido) ?? -1);
  const ficha = $derived(mundo?.names[indice] ?? null);
  const compania = $derived(mundo && indice >= 0 ? companiaDe(mundo, indice) : []);
  const visibles = $derived.by(() => {
    const buscado = plano(filtro);
    return (mundo?.names ?? [])
      .map((nombre, i) => ({ nombre, i }))
      .filter(
        ({ nombre }) =>
          nombre.name !== uniendo &&
          (!buscado || [nombre.name, ...nombre.merged].some((n) => plano(n).includes(buscado)))
      );
  });
  const conLineas = $derived(!filtro.trim() && !uniendo && (mundo?.links.length ?? 0) > 0);
  const lineas = $derived(mundo && conLineas ? arcos(mundo, ALTO, HUECO) : []);
  const filasConLineas = $derived(Math.max(0, ...lineas.map((l) => Math.max(l.a, l.b) + 1)));
  // Cada poco, y no a cada página: la lista no puede moverse mientras se mira.
  const tramo = $derived(Math.floor(posicion * 50));

  let pedido = 0;

  async function cargar(todo: boolean) {
    const este = ++pedido;
    try {
      const respuesta = await bookWorld(fileId, todo);
      if (este !== pedido) return;
      mundo = respuesta;
      fallo = null;
    } catch (error) {
      if (este !== pedido) return;
      fallo =
        (error as { code?: string } | null)?.code === 'FORMAT_UNSUPPORTED' ? 'sin-texto' : 'otro';
    }
  }

  $effect(() => {
    void tramo;
    const todo = entero;
    untrack(() => void cargar(todo));
  });

  // Los pasajes de lo elegido. Se piden al abrirlo, no con la lista.
  $effect(() => {
    const nombre = ficha?.name;
    const otro = conQuien;
    const todo = entero;
    if (!nombre) return;
    let vigente = true;
    pasajes = null;
    worldPassages(fileId, nombre, otro, todo)
      .then((lista) => {
        if (vigente) pasajes = lista;
      })
      .catch(() => {
        if (vigente) pasajes = [];
      });
    return () => {
      vigente = false;
    };
  });

  /** Lleva el foco a donde ha ido la vista: el botón pulsado ya no está. */
  async function enfocar(selector: string) {
    await tick();
    raiz?.querySelector<HTMLElement>(selector)?.focus();
  }

  function abrir(nombre: string) {
    if (uniendo) {
      const quien = uniendo;
      uniendo = null;
      filtro = '';
      void cambiar(quien, { kind: 'merge', into: nombre }).then((bien) => {
        if (bien) abrir(nombre);
      });
      return;
    }
    elegido = nombre;
    conQuien = null;
    void enfocar('.nb-mundo-volver button');
  }

  function volver() {
    const anterior = elegido;
    elegido = null;
    conQuien = null;
    void tick().then(() => {
      const filas = raiz?.querySelectorAll<HTMLElement>('.nb-mundo-fila') ?? [];
      Array.from(filas)
        .find((f) => f.dataset.nombre === anterior)
        ?.focus();
    });
  }

  function empezarAUnir() {
    uniendo = elegido;
    elegido = null;
    filtro = '';
    void enfocar('.nb-mundo-filtro input');
  }

  async function cambiar(nombre: string, cambio: NameChange): Promise<boolean> {
    noGuardado = false;
    const este = ++pedido;
    try {
      const respuesta = await changeBookName(fileId, nombre, cambio, entero);
      if (este === pedido) mundo = respuesta;
      return true;
    } catch {
      noGuardado = true;
      return false;
    }
  }

  async function quitar(nombre: string) {
    if (await cambiar(nombre, { kind: 'hide' })) {
      elegido = null;
      void enfocar('.nb-mundo-filtro input');
    }
  }

  function poner(plantilla: string, valores: Record<string, string>): string {
    return plantilla.replace(/\{(\w+)\}/g, (todo, clave: string) => valores[clave] ?? todo);
  }

  const llegado = $derived(mundo && mundo.until < 1 ? `${porcentajeLeido(mundo.until)} %` : null);
</script>

{#snippet franja(tramos: readonly number[])}
  {@const mayor = Math.max(1, ...tramos)}
  <span class="nb-mundo-franja" aria-hidden="true">
    {#each tramos as veces, i (i)}
      <span style:opacity={veces === 0 ? 0.12 : 0.4 + 0.6 * (veces / mayor)}></span>
    {/each}
  </span>
{/snippet}

<section class="nb-mundo" bind:this={raiz}>
  {#if noGuardado}
    <p class="nb-mundo-aviso" role="alert">{t.noGuardado}</p>
  {/if}

  {#if fallo && !mundo}
    <p class="nb-mundo-tenue" role="status">
      {fallo === 'sin-texto' ? t.sinTexto : t.noCarga}
    </p>
    {#if fallo === 'otro'}
      <Button variante="contorno" onclick={() => void cargar(entero)}>{t.reintentar}</Button>
    {/if}
  {:else if !mundo}
    <Spinner etiqueta={t.cargando} />
  {:else if ficha}
    <header class="nb-mundo-ficha">
      <span class="nb-mundo-volver">
        <IconButton etiqueta={t.volver} onclick={volver}><Icon nombre="atras" /></IconButton>
      </span>
      <div>
        <h3>{ficha.name}</h3>
        <p class="nb-mundo-tenue">
          {poner(t.menciones, { n: cifra.format(ficha.mentions) })}
        </p>
      </div>
    </header>

    {#if ficha.merged.length > 0}
      <p class="nb-mundo-unidos">
        <span>{poner(t.unidos, { lista: enLista.format(ficha.merged) })}</span>
        <Button variante="secundario" onclick={() => void cambiar(ficha.name, { kind: 'reset' })}
          >{t.separar}</Button
        >
      </p>
    {/if}

    <div class="nb-mundo-grande" role="img" aria-label={t.porDonde}>
      {@render franja(ficha.strip)}
    </div>
    <button type="button" class="nb-mundo-primera" onclick={() => alSaltar(ficha.first)}>
      <span>
        {t.primera}
        {#if ficha.first.title}<small>{ficha.first.title}</small>{/if}
      </span>
      <Icon nombre="adelante" tamano={18} />
    </button>

    {#if compania.length > 0}
      <h4 id="nb-mundo-con">{t.saleCon}</h4>
      <div class="nb-mundo-compania" role="group" aria-labelledby="nb-mundo-con">
        {#each compania as { indice: otro, juntos } (otro)}
          {@const nombre = mundo.names[otro]?.name ?? ''}
          <button
            type="button"
            class="nb-mundo-chip"
            aria-pressed={conQuien === nombre}
            aria-label={poner(t.juntos, { nombre, n: cifra.format(juntos) })}
            onclick={() => (conQuien = conQuien === nombre ? null : nombre)}
          >
            {nombre} <span>{cifra.format(juntos)}</span>
          </button>
        {/each}
      </div>
    {/if}

    <h4>{t.pasajes}</h4>
    {#if pasajes === null}
      <Spinner etiqueta={t.cargando} />
    {:else}
      <ol class="nb-mundo-pasajes">
        {#each pasajes as pasaje, i (i)}
          <li>
            <button
              type="button"
              class="nb-mundo-pasaje"
              title={t.irAlPasaje}
              onclick={() => alSaltar(pasaje.locator)}
            >
              {#if pasaje.locator.title}<small>{pasaje.locator.title}</small>{/if}
              <span>
                {#each senalar( pasaje.text, [ficha.name, ...ficha.merged, ...(conQuien ? [conQuien] : [])] ) as trozo, k (k)}{#if trozo.nombre}<strong
                      >{trozo.texto}</strong
                    >{:else}{trozo.texto}{/if}{/each}
              </span>
            </button>
          </li>
        {/each}
      </ol>
      {#if pasajes.length >= TOPE}
        <p class="nb-mundo-tenue">{poner(t.pasajesTope, { n: cifra.format(TOPE) })}</p>
      {/if}
    {/if}

    <footer class="nb-mundo-corregir">
      {#if mundo.names.length > 1}
        <Button variante="contorno" onclick={empezarAUnir}>{t.unir}</Button>
      {/if}
      <Button variante="contorno" onclick={() => void quitar(ficha.name)}>{t.quitar}</Button>
    </footer>
  {:else}
    {#if uniendo}
      <header class="nb-mundo-uniendo">
        <h3>{poner(t.unirTitulo, { nombre: uniendo })}</h3>
        <p class="nb-mundo-tenue">{t.unirDetalle}</p>
        <Button
          variante="secundario"
          onclick={() => {
            const nombre = uniendo;
            uniendo = null;
            if (nombre) abrir(nombre);
          }}>{t.cancelar}</Button
        >
      </header>
    {:else}
      <div class="nb-mundo-alcance">
        <div>
          <p>{entero ? t.entero : t.hastaAqui}{llegado && !entero ? ` · ${llegado}` : ''}</p>
          <p class="nb-mundo-tenue">{entero ? t.enteroDetalle : t.hastaAquiDetalle}</p>
        </div>
        {#if entero || mundo.until < 1}
          <Switch
            etiqueta={`${t.entero}. ${t.enteroDetalle}`}
            activo={entero}
            alCambiar={(v) => (entero = v)}
          />
        {/if}
      </div>
    {/if}

    {#if mundo.names.length === 0}
      <div class="nb-mundo-vacio">
        <Icon nombre="mundo" tamano={32} />
        {#if mundo.until < 1}
          <p>{t.vacioLeyendo}</p>
          <p class="nb-mundo-tenue">{t.vacioLeyendoDetalle}</p>
        {:else}
          <p>{t.vacio}</p>
        {/if}
      </div>
    {:else}
      <label class="nb-mundo-filtro">
        <Icon nombre="buscar" tamano={18} />
        <input type="search" bind:value={filtro} placeholder={t.filtrar} aria-label={t.filtrar} />
      </label>
      {#if visibles.length === 0}
        <p class="nb-mundo-tenue" role="status">{t.sinCoincidencias}</p>
      {/if}
      <div class="nb-mundo-nombres" class:nb-con-lineas={conLineas}>
        <ul aria-label={t.lista}>
          {#each visibles as { nombre, i } (nombre.name)}
            <li>
              <button
                type="button"
                class="nb-mundo-fila"
                data-nombre={nombre.name}
                onclick={() => abrir(nombre.name)}
              >
                <span class="nb-mundo-nombre">{nombre.name}</span>
                <span
                  class="nb-mundo-cuenta"
                  aria-label={poner(t.menciones, { n: cifra.format(nombre.mentions) })}
                  >{cifra.format(nombre.mentions)}</span
                >
                {@render franja(nombre.strip)}
              </button>
              {#if conLineas && i < filasConLineas}
                <span class="nb-mundo-nudo" aria-hidden="true"></span>
              {/if}
            </li>
          {/each}
        </ul>
        {#if conLineas}
          <svg
            class="nb-mundo-lineas"
            width={HUECO}
            height={filasConLineas * ALTO}
            role="img"
            aria-label={t.arcos}
          >
            {#each lineas as linea (`${linea.a}-${linea.b}`)}
              <path
                d={linea.trazo}
                stroke-width={1 + linea.peso * 2.5}
                opacity={0.25 + linea.peso * 0.6}
              />
            {/each}
          </svg>
        {/if}
      </div>
      {#if conLineas}<p class="nb-mundo-tenue">{t.arcos}</p>{/if}
    {/if}

    {#if mundo.hidden.length > 0 && !uniendo}
      <h4>{t.quitados}</h4>
      <div class="nb-mundo-compania">
        {#each mundo.hidden as nombre (nombre)}
          <button
            type="button"
            class="nb-mundo-chip"
            aria-label={poner(t.devolver, { nombre })}
            title={poner(t.devolver, { nombre })}
            onclick={() => void cambiar(nombre, { kind: 'reset' })}
          >
            {nombre}
            <Icon nombre="reintentar" tamano={14} />
          </button>
        {/each}
      </div>
    {/if}
  {/if}
</section>

<style>
  .nb-mundo {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-3);
  }

  .nb-mundo h3,
  .nb-mundo h4,
  .nb-mundo p {
    margin: 0;
  }

  .nb-mundo h3 {
    font-size: var(--nb-text-lg);
    overflow-wrap: anywhere;
  }

  .nb-mundo h4 {
    margin-block-start: var(--nb-space-2);
    font-size: var(--nb-text-sm);
    font-weight: 600;
  }

  .nb-mundo .nb-mundo-tenue {
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
  }

  .nb-mundo-aviso {
    color: var(--m3c-error);
    font-size: var(--nb-text-sm);
  }

  .nb-mundo-alcance,
  .nb-mundo-ficha,
  .nb-mundo-unidos {
    display: flex;
    align-items: center;
    gap: var(--nb-space-3);
    font-size: var(--nb-text-sm);
  }

  .nb-mundo-volver {
    display: inline-flex;
  }

  .nb-mundo-alcance,
  .nb-mundo-unidos {
    justify-content: space-between;
  }

  .nb-mundo-uniendo {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--nb-space-1);
  }

  .nb-mundo-vacio {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--nb-space-2);
    padding: var(--nb-space-6) var(--nb-space-3);
    text-align: center;
    color: var(--m3c-on-surface-variant);
  }

  .nb-mundo-filtro {
    display: flex;
    align-items: center;
    gap: var(--nb-space-2);
    padding: 0 var(--nb-space-3);
    border-radius: var(--nb-radius-full);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface-variant);
  }

  .nb-mundo-filtro input {
    flex: 1;
    min-width: 0;
    height: 40px;
    border: none;
    border-radius: var(--nb-radius-full);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-sm);
  }

  .nb-mundo-nombres {
    position: relative;
  }

  .nb-mundo-nombres ul,
  .nb-mundo-pasajes {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-mundo-nombres li {
    position: relative;
    height: 48px;
  }

  .nb-con-lineas ul {
    margin-inline-end: calc(56px + var(--nb-space-2));
  }

  .nb-mundo-fila {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-content: center;
    gap: 6px var(--nb-space-2);
    box-sizing: border-box;
    width: 100%;
    height: 48px;
    padding: 0 var(--nb-space-2);
    border: none;
    border-radius: var(--nb-radius-md);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-sm);
    text-align: start;
    cursor: pointer;
  }

  .nb-mundo-fila > :global(.nb-mundo-franja) {
    grid-column: 1 / -1;
  }

  .nb-mundo-nombre {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nb-mundo-cuenta {
    font-size: var(--nb-text-xs);
    font-variant-numeric: tabular-nums;
    color: var(--m3c-on-surface-variant);
  }

  .nb-mundo-fila:hover,
  .nb-mundo-pasaje:hover,
  .nb-mundo-primera:hover {
    background: color-mix(in srgb, var(--m3c-on-surface) 8%, transparent);
  }

  .nb-mundo-franja {
    display: flex;
    gap: 1px;
    height: 4px;
  }

  .nb-mundo-franja > span {
    flex: 1;
    border-radius: 1px;
    background: var(--m3c-primary);
  }

  .nb-mundo-grande .nb-mundo-franja {
    height: 20px;
  }

  .nb-mundo-nudo {
    position: absolute;
    top: 21px;
    right: -8px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--m3c-primary);
  }

  .nb-mundo-lineas {
    position: absolute;
    top: 0;
    right: 0;
    fill: none;
    stroke: var(--m3c-primary);
    pointer-events: none;
  }

  .nb-mundo-primera,
  .nb-mundo-pasaje {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-2);
    width: 100%;
    padding: var(--nb-space-2) var(--nb-space-3);
    border: none;
    border-radius: var(--nb-radius-md);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-sm);
    text-align: start;
    cursor: pointer;
  }

  .nb-mundo small {
    display: block;
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
  }

  .nb-mundo-pasajes {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-2);
  }

  .nb-mundo-pasaje {
    flex-direction: column;
    align-items: flex-start;
    gap: var(--nb-space-1);
    line-height: 1.5;
  }

  .nb-mundo-pasaje strong {
    font-weight: 600;
    color: var(--m3c-primary);
  }

  .nb-mundo-compania,
  .nb-mundo-corregir {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-2);
  }

  .nb-mundo-corregir {
    margin-block-start: var(--nb-space-3);
  }

  .nb-mundo-chip {
    display: inline-flex;
    align-items: center;
    gap: var(--nb-space-1);
    min-height: 32px;
    padding: 0 var(--nb-space-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-full);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-xs);
    cursor: pointer;
  }

  .nb-mundo-chip > span {
    color: var(--m3c-on-surface-variant);
  }

  .nb-mundo-chip:hover {
    background: color-mix(in srgb, var(--m3c-on-surface) 8%, transparent);
  }

  .nb-mundo-chip[aria-pressed='true'],
  .nb-mundo-chip[aria-pressed='true'] > span {
    border-color: transparent;
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
</style>
