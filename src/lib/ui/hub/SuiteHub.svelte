<!--
  @component
  Ecosistema NB Hub en Ajustes → NB Hub: módulos compilados, publicación en el tablero,
  Llave Soberana para copias cifradas `.nbbackup` y modelos de IA de la ruta compartida.
-->
<script lang="ts">
  import { onMount } from 'svelte';

  import { elegirCopiaCifrada, NbError } from '$core/ipc';
  import {
    type EstadoLlave,
    type EstadoModelosSuite,
    type EstadoSuite,
    estadoLlaveSuite,
    anotarCompraLibro,
    estadoSuite,
    fijarMetaLectura,
    decimalesIso,
    fijarPuente,
    abrirRutaSuite,
    lecturasDeSalud,
    modelosSuite,
    musicaDeLectura,
    type PuentesSuite,
    puentesSuite,
    olvidarLlaveSuite,
    publicarEnTablero,
    restaurarCopiaCifrada,
    usarLlaveSuite
  } from '$core/ipc/hub';
  import type { LecturaPorTema } from '$lib/bindings';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_SUITE } from '$lib/i18n/locales/suite';

  import { notificar } from '../avisos.svelte';
  import Button from '../Button.svelte';
  import Field from '../Field.svelte';
  import Switch from '../Switch.svelte';
  import Seccion from '../vistas/Seccion.svelte';

  const t = $derived(TEXTOS_SUITE[idioma()]);
  let suite = $state<EstadoSuite | null>(null);
  let llave = $state<EstadoLlave | null>(null);
  let modelos = $state<EstadoModelosSuite | null>(null);
  let frase = $state('');
  let custodiar = $state(false);
  let ocupado = $state(false);
  let puentes = $state<PuentesSuite | null>(null);
  let compraTitulo = $state('');
  let compraImporte = $state('');
  let compraMoneda = $state('EUR');
  const NOMBRES: Record<string, string> = {
    'nb.selfcare': 'NB SelfCare',
    'nb.capital': 'NB Capital',
    'nb.sound': 'NB Sound',
    'nb.hub': 'NB Hub',
    'nb.vault': 'NB Vault'
  };
  const activoPuente = (id: string) => puentes?.puentes.find((p) => p.id === id)?.activo === true;

  const gib = (b: number) =>
    `${(b / 1024 ** 3).toLocaleString(idioma(), { maximumFractionDigits: 1 })} GB`;

  onMount(() => {
    void estadoSuite()
      .then((e) => {
        suite = e;
        if (e.modulos.copias) void estadoLlaveSuite().then((l) => (llave = l));
        if (e.modulos.modelos) void modelosSuite().then((m) => (modelos = m));
        void puentesSuite().then((p) => (puentes = p));
      })
      .catch(() => {});
  });

  async function trabajar(accion: () => Promise<void>, error = t.fallo) {
    if (ocupado) return;
    ocupado = true;
    try {
      await accion();
    } catch {
      notificar.error(error);
    } finally {
      ocupado = false;
    }
  }

  const alPublicar = (activo: boolean) =>
    trabajar(async () => {
      suite = await publicarEnTablero(activo);
    });

  function usar() {
    void (async () => {
      if (ocupado) return;
      ocupado = true;
      try {
        llave = await usarLlaveSuite(frase, custodiar);
        frase = '';
      } catch (e) {
        const codigo = e instanceof NbError ? e.code : '';
        notificar.error(codigo === 'PATH_NOT_ALLOWED' ? t.fraseInvalida : t.llaveroNoDisponible);
      } finally {
        ocupado = false;
      }
    })();
  }

  const olvidar = () =>
    trabajar(async () => {
      llave = await olvidarLlaveSuite();
    }, t.llaveroNoDisponible);

  const alPuente = (id: string, activo: boolean) =>
    trabajar(async () => {
      puentes = await fijarPuente(id, activo);
    });

  const alMeta = (valor: string) =>
    trabajar(async () => {
      const n = Math.max(0, Math.min(1440, Math.round(Number(valor) || 0)));
      puentes = await fijarMetaLectura(n);
    });

  const anotar = () =>
    trabajar(async () => {
      const moneda = compraMoneda.trim().toUpperCase();
      const importe = Math.round(
        Number(compraImporte.replace(',', '.')) * 10 ** decimalesIso(moneda)
      );
      puentes = await anotarCompraLibro({
        titulo: compraTitulo,
        importe,
        moneda,
        fecha: Math.floor(Date.now() / 1000)
      });
      compraTitulo = '';
      compraImporte = '';
      notificar.exito(t.compraAnotada);
    });

  const musica = () => trabajar(() => musicaDeLectura());

  let lecturas = $state<LecturaPorTema[] | null>(null);
  const cargarLecturas = async () => {
    lecturas = activoPuente('lecturas') ? await lecturasDeSalud().catch(() => null) : null;
  };
  $effect(() => {
    if (puentes) void cargarLecturas();
  });
  const abrirLibro = (fileId: string) =>
    trabajar(() => abrirRutaSuite(`nb-books://libro/${fileId}`));

  const restaurar = () =>
    trabajar(async () => {
      const ruta = await elegirCopiaCifrada(t.restaurar);
      if (!ruta) return;
      await restaurarCopiaCifrada(ruta);
      notificar.exito(t.restaurada);
    }, t.restaurarFallo);

  /** Lo que se dice de un modelo en este equipo, de corrido y sin repetir la gráfica. */
  const comoVa = (r: NonNullable<typeof modelos>['recomendaciones'][number]): string =>
    [
      t.nivel[r.nivel] ?? r.nivel,
      r.sugerido ? t.sugerido : null,
      r.acelerado ? t.acelerado : null,
      ...r.motivos.filter((m) => !(r.acelerado && m === 'MODEL_GPU_OK')).map((m) => t.motivo[m])
    ]
      .filter(Boolean)
      .join(' · ');
</script>

<Seccion titulo={t.titulo}>
  <p class="nb-ayuda">{t.descripcion}</p>
  {#if suite}
    {#if suite.carpetaTablero}
      <div class="nb-fila">
        <span class="nb-fila-texto">
          {t.publicar}
          <span class="nb-ayuda">{t.publicarAyuda}</span>
        </span>
        <Switch
          etiqueta={t.publicar}
          activo={suite.tablero}
          deshabilitado={ocupado}
          alCambiar={alPublicar}
        />
      </div>
    {:else}
      <p class="nb-ayuda">{t.sinCarpeta}</p>
    {/if}

    <h3 class="nb-subtitulo">{t.modulos}</h3>
    <ul class="nb-lista-modulos">
      <li><span>{t.moduloTablero}</span><span class="nb-ayuda">{t.incluido}</span></li>
      <li>
        <span>{t.moduloCopias}</span><span class="nb-ayuda"
          >{suite.modulos.copias ? t.incluido : t.noIncluido}</span
        >
      </li>
      <li>
        <span>{t.moduloModelos}</span><span class="nb-ayuda"
          >{suite.modulos.modelos ? t.incluido : t.noIncluido}</span
        >
      </li>
      <li><span>{t.moduloMesh}</span><span class="nb-ayuda">{t.noIncluido}</span></li>
    </ul>
    <p class="nb-ayuda">{t.meshEnHub}</p>
  {/if}
</Seccion>

{#if puentes}
  <Seccion titulo={t.puentesTitulo}>
    <p class="nb-ayuda">{t.puentesAyuda}</p>
    {#each puentes.puentes as p (p.id)}
      {@const [nombre, ayuda] = t.puente[p.id] ?? [p.id, '']}
      <div class="nb-fila">
        <span class="nb-fila-texto">
          {nombre}
          <span class="nb-ayuda">
            {p.disponible || p.id === 'vault' ? ayuda : t.noInstalada(NOMBRES[p.app] ?? p.app)}
          </span>
        </span>
        <Switch
          etiqueta={nombre}
          activo={p.activo}
          deshabilitado={ocupado || !p.disponible}
          alCambiar={(v) => void alPuente(p.id, v)}
        />
      </div>
    {/each}
    {#if activoPuente('habitos')}
      <Field etiqueta={t.metaMinutos}>
        {#snippet children(atributos)}
          <input
            {...atributos}
            class="nb-entrada"
            type="number"
            min="0"
            max="1440"
            value={puentes?.metaMinutos ?? 0}
            onchange={(e) => void alMeta(e.currentTarget.value)}
          />
        {/snippet}
      </Field>
    {/if}
    {#if activoPuente('compras')}
      <Field etiqueta={t.compraTitulo}>
        {#snippet children(atributos)}
          <input {...atributos} class="nb-entrada" type="text" bind:value={compraTitulo} />
        {/snippet}
      </Field>
      <Field etiqueta={t.compraImporte}>
        {#snippet children(atributos)}
          <input
            {...atributos}
            class="nb-entrada"
            type="text"
            inputmode="decimal"
            bind:value={compraImporte}
          />
        {/snippet}
      </Field>
      <Field etiqueta={t.compraMoneda}>
        {#snippet children(atributos)}
          <input
            {...atributos}
            class="nb-entrada"
            type="text"
            maxlength="3"
            bind:value={compraMoneda}
          />
        {/snippet}
      </Field>
      <p class="nb-ayuda" role="status">{t.compras(puentes.compras)}</p>
      <div class="nb-acciones-diagnostico">
        <Button
          deshabilitado={ocupado ||
            !compraTitulo.trim() ||
            !(Number(compraImporte.replace(',', '.')) > 0)}
          onclick={() => void anotar()}>{t.anotarCompra}</Button
        >
      </div>
    {/if}
    {#if activoPuente('lecturas') && lecturas}
      <h3 class="nb-ayuda">{t.lecturasTitulo}</h3>
      {#if lecturas.length === 0}
        <p class="nb-ayuda" role="status">{t.lecturasSinTemas}</p>
      {/if}
      {#each lecturas as tema (tema.clave)}
        <p class="nb-ayuda"><strong>{tema.nombre}</strong></p>
        {#if tema.libros.length === 0}
          <p class="nb-ayuda">{t.lecturasVacio}</p>
        {:else}
          <div class="nb-acciones-diagnostico">
            {#each tema.libros as libro (libro.fileId)}
              <Button deshabilitado={ocupado} onclick={() => void abrirLibro(libro.fileId)}
                >{libro.titulo}{libro.autor ? ` · ${libro.autor}` : ''}</Button
              >
            {/each}
          </div>
        {/if}
      {/each}
    {/if}
    {#if activoPuente('musica')}
      <div class="nb-acciones-diagnostico">
        <Button deshabilitado={ocupado} onclick={() => void musica()}>{t.musica}</Button>
      </div>
    {/if}
  </Seccion>
{/if}

{#if suite?.modulos.copias}
  <Seccion titulo={t.llaveTitulo}>
    <p class="nb-ayuda">{t.llaveAyuda}</p>
    {#if llave}
      <p class="nb-ayuda" role="status">
        {llave.deHub ? t.llaveDeHub : llave.cargada ? t.llaveCargada : t.llaveNoCargada}
        {#if llave.custodiada}{t.llaveCustodiada}{/if}
      </p>
      {#if llave.cargada}
        <p class="nb-ayuda">{t.olvidarAviso}</p>
        <div class="nb-acciones-diagnostico">
          <Button deshabilitado={ocupado} onclick={() => void olvidar()}>{t.olvidar}</Button>
          <Button deshabilitado={ocupado} onclick={() => void restaurar()}>{t.restaurar}</Button>
        </div>
        <p class="nb-ayuda">{t.restaurarAyuda}</p>
      {:else}
        <Field etiqueta={t.frase} descripcion={t.fraseAyuda}>
          {#snippet children(atributos)}
            <input
              {...atributos}
              class="nb-entrada"
              type="password"
              autocomplete="off"
              spellcheck="false"
              bind:value={frase}
            />
          {/snippet}
        </Field>
        <div class="nb-fila">
          <span class="nb-fila-texto">{t.custodiar}</span>
          <Switch etiqueta={t.custodiar} activo={custodiar} alCambiar={(v) => (custodiar = v)} />
        </div>
        <div class="nb-acciones-diagnostico">
          <Button deshabilitado={ocupado || frase.trim().split(/\s+/).length < 12} onclick={usar}>
            {ocupado ? t.trabajando : t.usar}
          </Button>
        </div>
      {/if}
    {/if}
  </Seccion>
{/if}

{#if modelos}
  <Seccion titulo={t.modelosTitulo}>
    {#if modelos.ruta}
      <p class="nb-ayuda"><strong>{t.modelosRuta}</strong>: {modelos.ruta}</p>
    {/if}
    <p class="nb-ayuda">{modelos.compartida ? t.modelosEnUso : t.modelosPropios}</p>
    <p class="nb-ayuda">{t.equipo(gib(modelos.ramBytes), modelos.nucleos)}</p>
    <ul class="nb-lista-modulos">
      {#each modelos.recomendaciones as r (r.id)}
        <li class="nb-modelo-suite">
          <span>{r.nombre}</span>
          <span class="nb-ayuda">{comoVa(r)}</span>
        </li>
      {/each}
    </ul>
  </Seccion>
{/if}

<style>
  .nb-subtitulo {
    margin: var(--nb-espacio-3, 0.75rem) 0 var(--nb-espacio-1, 0.25rem);
    font: inherit;
    font-weight: 600;
  }
  .nb-lista-modulos {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: var(--nb-espacio-1, 0.25rem);
  }
  .nb-lista-modulos li {
    display: flex;
    justify-content: space-between;
    gap: var(--nb-espacio-2, 0.5rem);
    flex-wrap: wrap;
    font-size: var(--nb-text-sm);
  }

  .nb-lista-modulos li.nb-modelo-suite {
    flex-direction: column;
    gap: 0;
  }
</style>
