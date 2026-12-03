import { useEffect, useMemo, useState } from 'react';
import { useForm, useWatch } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import {
  ArrowLeft,
  ArrowRight,
  Box,
  Check,
  CheckCircle2,
  ChevronRight,
  CircleHelp,
  Code2,
  Download,
  FileCode2,
  Hammer,
  Layers3,
  LoaderCircle,
  PackageCheck,
  Server,
  ShieldCheck,
  Sparkles,
  TerminalSquare,
  WandSparkles,
} from 'lucide-react';
import {
  componentOptions,
  defaultValues,
  libraryOptions,
  projectSchema,
  toProjectConfig,
  utilityOptions,
} from './lib/projectConfig';
import vibemcLogo from './assets/vibemc-logo.png';
import paperIcon from './assets/platform-icons/paper.ico';
import foliaIcon from './assets/platform-icons/folia-logo.png';
import purpurIcon from './assets/platform-icons/purpur.svg';
import pufferfishIcon from './assets/platform-icons/pufferfish.png';
import leafIcon from './assets/platform-icons/leaf.png';
import spigotIcon from './assets/platform-icons/spigot.ico';
import { useProjectStore } from './store';
import './App.css';

const steps = [
  { title: 'Tu plugin', description: 'Nombre y datos', icon: FileCode2 },
  { title: 'Servidor', description: 'Plataforma y build', icon: Server },
  { title: 'Componentes', description: 'Funciones y librerías', icon: Layers3 },
  { title: 'Generar', description: 'Validar y compilar', icon: PackageCheck },
];

const fieldsByStep = [
  ['name', 'description', 'version', 'group', 'artifact', 'package', 'authors', 'website'],
  ['platform', 'minecraft_version', 'java_version', 'build_system'],
  ['components', 'utils', 'libraries', 'database_driver', 'cache_backend'],
  [],
];

const platforms = [
  ['paper', 'Paper', 'La plataforma más extendida.', paperIcon],
  ['folia', 'Folia', 'Multihilo con regiones.', foliaIcon],
  ['purpur', 'Purpur', 'Fork con opciones adicionales.', purpurIcon],
  ['pufferfish', 'Pufferfish', 'Fork orientado al rendimiento.', pufferfishIcon],
  ['leaf', 'Leaf', 'Fork de alto rendimiento.', leafIcon],
  ['spigot', 'Spigot', 'Compatibilidad amplia.', spigotIcon],
];

function Field({ label, hint, error, children, className = '' }) {
  return (
    <label className={`field ${className}`}>
      <span className="field-label">{label}</span>
      {children}
      {error ? <span className="field-error">{error}</span> : hint && <span className="field-hint">{hint}</span>}
    </label>
  );
}

function TextInput({ register, name, placeholder, type = 'text', ...props }) {
  return <input {...register(name)} name={name} type={type} placeholder={placeholder} {...props} />;
}

function PlatformMark({ src, title }) {
  const [available, setAvailable] = useState(true);

  return (
    <span className="platform-mark" aria-hidden="true">
      {available ? <img src={src} alt="" onError={() => setAvailable(false)} /> : <span>{title.charAt(0)}</span>}
    </span>
  );
}

function ToggleCard({ register, name, title, description, compact = false }) {
  return (
    <label className={`toggle-card ${compact ? 'toggle-card-compact' : ''}`}>
      <input type="checkbox" {...register(name)} />
      <span className="toggle-indicator"><Check size={14} strokeWidth={3} /></span>
      <span className="toggle-copy">
        <span className="toggle-title">{title}</span>
        {description && <span className="toggle-description">{description}</span>}
      </span>
    </label>
  );
}

function App() {
  const savedConfig = useProjectStore((state) => state.config);
  const setConfig = useProjectStore((state) => state.setConfig);
  const [step, setStep] = useState(0);
  const [validatedConfig, setValidatedConfig] = useState('');
  const [projectId, setProjectId] = useState(null);
  const [projectDirectory, setProjectDirectory] = useState('');
  const [busy, setBusy] = useState('');
  const [report, setReport] = useState(null);
  const hasDesktopBridge = Boolean(window.vibemc);
  const [engineStatus, setEngineStatus] = useState(() => ({
    loading: hasDesktopBridge,
    available: false,
    version: '',
    error: '',
  }));
  const {
    register,
    control,
    trigger,
    getValues,
    formState: { errors },
  } = useForm({
    resolver: zodResolver(projectSchema),
    defaultValues: savedConfig || defaultValues,
    mode: 'onTouched',
  });
  const values = useWatch({ control });
  const projectConfig = useMemo(() => toProjectConfig(values), [values]);
  const fingerprint = useMemo(() => JSON.stringify(projectConfig), [projectConfig]);

  useEffect(() => {
    if (!window.vibemc) return undefined;
    let active = true;
    window.vibemc.getEngineStatus()
      .then((status) => {
        if (active) setEngineStatus({ loading: false, ...status });
      })
      .catch((error) => {
        if (active) {
          setEngineStatus({
            loading: false,
            available: false,
            version: '',
            error: error instanceof Error ? error.message : String(error),
          });
        }
      });
    return () => { active = false; };
  }, []);

  function saveDraft() {
    setConfig({ ...defaultValues, ...getValues() });
    setValidatedConfig('');
    setProjectId(null);
    setProjectDirectory('');
  }

  async function advance() {
    const valid = await trigger(fieldsByStep[step], { shouldFocus: true });
    if (valid) setStep((current) => Math.min(current + 1, steps.length - 1));
  }

  async function runAction(label, action) {
    setBusy(label);
    setReport(null);
    try {
      const result = await action();
      if (result?.cancelled) {
        setReport({ kind: 'info', title: 'Acción cancelada', output: '' });
      } else if (result?.ok) {
        setReport({ kind: 'success', title: 'Operación completada', output: result.output || '' });
        return result;
      } else {
        setReport({
          kind: 'error',
          title: 'La operación no pudo completarse',
          output: result?.output || 'El motor terminó con un error sin salida adicional.',
        });
      }
      return result;
    } catch (error) {
      setReport({
        kind: 'error',
        title: 'No se pudo completar la operación',
        output: error instanceof Error ? error.message : String(error),
      });
      return null;
    } finally {
      setBusy('');
    }
  }

  async function validateProject() {
    const valid = await trigger(undefined, { shouldFocus: true });
    if (!valid) {
      setReport({ kind: 'error', title: 'Revisa los datos del proyecto', output: 'Hay campos requeridos o con formato incorrecto.' });
      return;
    }
    const result = await runAction('validate', () => {
      if (!window.vibemc) throw new Error('Abre VibeMC como aplicación de escritorio para conectar el motor Rust.');
      return window.vibemc.validateConfig(toProjectConfig(getValues()));
    });
    if (result?.ok) setValidatedConfig(fingerprint);
  }

  async function generateProject() {
    const valid = await trigger(undefined, { shouldFocus: true });
    if (!valid) {
      setReport({ kind: 'error', title: 'Revisa los datos del proyecto', output: 'Hay campos requeridos o con formato incorrecto.' });
      setStep(0);
      return;
    }
    const result = await runAction('generate', () => {
      if (!window.vibemc) throw new Error('Abre VibeMC como aplicación de escritorio para conectar el motor Rust.');
      return window.vibemc.generateProject(toProjectConfig(getValues()));
    });
    if (result?.projectDirectory) setProjectDirectory(result.projectDirectory);
    if (result?.ok) {
      setProjectId(result.projectId);
      setValidatedConfig(fingerprint);
    }
  }

  const enabledComponents = Object.values(values.components || {}).filter(Boolean).length;
  const enabledLibraries = values.libraries?.length || 0;
  const currentStep = steps[step];
  const CurrentIcon = currentStep.icon;

  return (
    <main className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <picture className="brand-picture">
            <source media="(max-width: 800px)" srcSet="./vibemc-icon.png" />
            <img className="brand-logo" src={vibemcLogo} alt="VibeMC Plugin Studio" />
          </picture>
        </div>

        <div className="workspace-label">ESPACIO DE TRABAJO</div>
        <nav className="step-nav" aria-label="Pasos del generador">
          {steps.map((item, index) => {
            const Icon = item.icon;
            const active = step === index;
            const complete = step > index;
            return (
              <button
                type="button"
                key={item.title}
                className={`step-link ${active ? 'active' : ''} ${complete ? 'complete' : ''}`}
                onClick={() => index < step && setStep(index)}
                aria-current={active ? 'step' : undefined}
                disabled={index > step || Boolean(busy)}
              >
                <span className="step-icon">{complete ? <Check size={16} /> : <Icon size={17} />}</span>
                <span className="step-text"><strong>{item.title}</strong><small>{item.description}</small></span>
                {active && <ChevronRight className="step-arrow" size={16} />}
              </button>
            );
          })}
        </nav>

        <div className="sidebar-bottom">
          <div className="engine-card">
            <span className={`status-dot ${engineStatus.available ? 'online' : ''}`} />
            <div>
              <strong>
                {!hasDesktopBridge
                  ? 'Vista previa web'
                  : engineStatus.loading
                    ? 'Detectando motor local…'
                    : engineStatus.available
                      ? 'Motor local listo'
                      : 'Motor local no disponible'}
              </strong>
              <span>
                {!hasDesktopBridge
                  ? 'Abre la app desktop para generar'
                  : engineStatus.available
                    ? engineStatus.version
                    : engineStatus.error || 'No se pudo iniciar el CLI de Rust'}
              </span>
            </div>
          </div>
          <div className="sidebar-foot"><ShieldCheck size={14} /> Tus archivos se quedan en tu equipo</div>
        </div>
      </aside>

      <section className="main-panel">
        <header className="topbar">
          <div className="breadcrumb"><span>Proyectos</span><ChevronRight size={14} /><strong>Nuevo plugin</strong></div>
          <div className="topbar-right">
            <span className="local-badge"><span /> LOCAL</span>
            <button type="button" className="help-button" title="El motor valida la compatibilidad con los registros incluidos." aria-label="Ayuda sobre VibeMC"><CircleHelp size={18} /></button>
          </div>
        </header>

        <div className="content-wrap">
          <div className="page-heading">
            <div>
              <div className="eyebrow"><span>PASO {String(step + 1).padStart(2, '0')}</span><span className="eyebrow-divider" /> CONFIGURADOR</div>
              <h1>{step === 0 ? 'Dale forma a tu plugin' : step === 1 ? 'Elige tu plataforma' : step === 2 ? 'Construye tu base' : 'Listo para generar'}</h1>
              <p>{step === 0 ? 'Define los datos iniciales. VibeMC se encarga de crear el proyecto Java.' : step === 1 ? 'Elige el servidor objetivo y las herramientas del proyecto.' : step === 2 ? 'Activa solo los sistemas que necesitas; podrás ampliar el código generado después.' : 'Valida la compatibilidad y crea un proyecto compilable en tu equipo.'}</p>
            </div>
            <div className="heading-stamp"><CurrentIcon size={19} /><span>{step + 1}<i>/</i>4</span></div>
          </div>

          <div className="progress-track" aria-label={`Paso ${step + 1} de 4`}>
            {steps.map((item, index) => <span key={item.title} className={index <= step ? 'filled' : ''} />)}
          </div>

          <form onSubmit={(event) => event.preventDefault()} onChange={saveDraft} noValidate>
            {step === 0 && (
              <div className="form-section">
                <div className="section-title"><span className="section-number">01</span><div><h2>Información del proyecto</h2><p>Esto identifica tu plugin y el artefacto Java que se compilará.</p></div></div>
                <div className="form-grid">
                  <Field label="Nombre del plugin" error={errors.name?.message}>
                    <TextInput register={register} name="name" placeholder="Ej. Sky Wars" autoComplete="off" />
                  </Field>
                  <Field label="Versión" hint="Formato SemVer · ej. 1.0.0" error={errors.version?.message}>
                    <TextInput register={register} name="version" placeholder="1.0.0" />
                  </Field>
                  <Field label="Descripción" hint="Breve resumen que aparecerá en el descriptor del plugin." error={errors.description?.message} className="field-wide">
                    <textarea {...register('description')} rows="3" placeholder="¿Qué hace tu plugin?" />
                  </Field>
                </div>

                <div className="section-divider" />
                <div className="section-title section-title-small"><span className="section-number">02</span><div><h2>Identificadores Java</h2><p>Se usan para las coordenadas Maven y el paquete principal.</p></div></div>
                <div className="form-grid">
                  <Field label="Group ID" hint="Dominio inverso, por ejemplo com.equipo" error={errors.group?.message}>
                    <TextInput register={register} name="group" placeholder="dev.ejemplo" />
                  </Field>
                  <Field label="Artifact ID" hint="Nombre de carpeta y artefacto" error={errors.artifact?.message}>
                    <TextInput register={register} name="artifact" placeholder="mi-plugin" />
                  </Field>
                  <Field label="Paquete Java" hint="Ej. dev.ejemplo.miplugin" error={errors.package?.message} className="field-wide">
                    <TextInput register={register} name="package" placeholder="dev.ejemplo.miplugin" />
                  </Field>
                  <Field label="Autores" hint="Separa varios autores con comas" error={errors.authors?.message}>
                    <TextInput register={register} name="authors" placeholder="Tu nombre" />
                  </Field>
                  <Field label="Sitio web" hint="Opcional" error={errors.website?.message}>
                    <TextInput register={register} name="website" placeholder="https://ejemplo.com" />
                  </Field>
                </div>
                <div className="inline-note"><Sparkles size={16} /><span>El motor Rust comprueba los identificadores y la versión real antes de generar.</span></div>
              </div>
            )}

            {step === 1 && (
              <div className="form-section">
                <div className="section-title"><span className="section-number">01</span><div><h2>Servidor de destino</h2><p>Las versiones disponibles se verifican contra el registro local del motor.</p></div></div>
                <div className="platform-grid">
                  {platforms.map(([id, title, description, icon]) => (
                    <label className={`platform-card ${values.platform === id ? 'selected' : ''}`} key={id}>
                      <input type="radio" value={id} {...register('platform')} />
                      <PlatformMark src={icon} title={title} />
                      <span className="platform-title">{title}</span>
                      <span className="platform-description">{description}</span>
                      {values.platform === id && <CheckCircle2 className="platform-check" size={17} />}
                    </label>
                  ))}
                </div>
                <div className="form-grid platform-fields">
                  <Field label="Versión de Minecraft" hint="Versión del registro de compatibilidad" error={errors.minecraft_version?.message}>
                    <TextInput register={register} name="minecraft_version" placeholder="26.3" />
                  </Field>
                  <Field label="Versión de Java" hint="Java 21 y 25 LTS">
                    <select {...register('java_version')}>
                      <option value="java21">Java 21 · LTS</option>
                      <option value="java25">Java 25 · LTS</option>
                    </select>
                  </Field>
                </div>
                <div className="section-divider" />
                <div className="section-title section-title-small"><span className="section-number">02</span><div><h2>Sistema de compilación</h2><p>VibeMC genera las dependencias y tareas del build.</p></div></div>
                <div className="choice-row">
                  <label className={`choice-card ${values.build_system === 'gradle_kotlin_dsl' ? 'selected' : ''}`}>
                    <input type="radio" value="gradle_kotlin_dsl" {...register('build_system')} />
                    <span className="choice-icon"><Hammer size={18} /></span><span><strong>Gradle Kotlin DSL</strong><small>Recomendado · build.gradle.kts</small></span>
                    {values.build_system === 'gradle_kotlin_dsl' && <CheckCircle2 size={17} className="choice-check" />}
                  </label>
                  <label className={`choice-card ${values.build_system === 'maven' ? 'selected' : ''}`}>
                    <input type="radio" value="maven" {...register('build_system')} />
                    <span className="choice-icon"><Code2 size={18} /></span><span><strong>Maven</strong><small>pom.xml</small></span>
                    {values.build_system === 'maven' && <CheckCircle2 size={17} className="choice-check" />}
                  </label>
                </div>
                <div className="inline-note"><CircleHelp size={16} /><span>El soporte y las advertencias dependen de la plataforma y versión elegidas. La validación no descarga nada.</span></div>
              </div>
            )}

            {step === 2 && (
              <div className="form-section">
                <div className="section-title"><span className="section-number">01</span><div><h2>Sistemas del plugin</h2><p>Activa los módulos que quieres que el generador incluya.</p></div><span className="count-chip">{enabledComponents} activos</span></div>
                <div className="toggle-grid">
                  {componentOptions.map(([id, title, description]) => (
                    <ToggleCard key={id} register={register} name={`components.${id}`} title={title} description={description} />
                  ))}
                </div>
                <div className="section-divider" />
                <div className="section-title section-title-small"><span className="section-number">02</span><div><h2>Utilidades</h2><p>Helpers opcionales para tareas comunes.</p></div></div>
                <div className="utility-grid">
                  {utilityOptions.map(([id, title]) => <ToggleCard key={id} register={register} name={`utils.${id}`} title={title} compact />)}
                </div>
                <div className="section-divider" />
                <div className="section-title section-title-small"><span className="section-number">03</span><div><h2>Base de datos y caché</h2><p>Elige la infraestructura del plugin generado.</p></div></div>
                <div className="form-grid">
                  <Field label="Base de datos">
                    <select {...register('database_driver')}>
                      <option value="none">Ninguna</option><option value="sqlite">SQLite</option><option value="mysql">MySQL</option><option value="postgres">PostgreSQL</option>
                    </select>
                  </Field>
                  <Field label="Caché">
                    <select {...register('cache_backend')}>
                      <option value="none">Ninguna</option><option value="in_memory">En memoria</option><option value="redis">Redis</option>
                    </select>
                  </Field>
                </div>
                {(values.database_driver !== 'none' || values.cache_backend !== 'none') && (
                  <div className="inline-note"><ShieldCheck size={16} /><span>Las credenciales no se escriben en el código generado; configura variables de entorno en tu servidor.</span></div>
                )}
                <div className="section-divider" />
                <div className="section-title section-title-small"><span className="section-number">04</span><div><h2>Librerías</h2><p>Selecciona dependencias opcionales reconocidas por el registro del motor.</p></div><span className="count-chip">{enabledLibraries} elegidas</span></div>
                <div className="library-grid">
                  {libraryOptions.map(([id, title]) => (
                    <label className={`library-chip ${values.libraries?.includes(id) ? 'selected' : ''}`} key={id}>
                      <input type="checkbox" value={id} {...register('libraries')} />
                      <span className="library-dot" />{title}
                    </label>
                  ))}
                </div>
                <div className="architecture-note"><Layers3 size={16} /><span>La arquitectura de un módulo está habilitada en este MVP. Las variantes multi-módulo y NMS todavía no se ofrecen en el wizard.</span></div>
              </div>
            )}

            {step === 3 && (
              <div className="form-section review-section">
                <div className="review-hero">
                  <div className="review-icon"><WandSparkles size={23} /></div>
                  <div><span className="review-kicker">RESUMEN DE CONFIGURACIÓN</span><h2>{values.name || 'Nuevo plugin'}</h2><p>{values.description || 'Sin descripción'}</p></div>
                </div>
                <div className="summary-grid">
                  <div className="summary-card"><span>PLATAFORMA</span><strong>{platforms.find(([id]) => id === values.platform)?.[1]} <i>{values.minecraft_version}</i></strong></div>
                  <div className="summary-card"><span>JAVA · BUILD</span><strong>{values.java_version === 'java25' ? 'Java 25' : 'Java 21'} <i>{values.build_system === 'maven' ? 'Maven' : 'Gradle Kotlin DSL'}</i></strong></div>
                  <div className="summary-card"><span>PAQUETE</span><strong className="mono-value">{values.package}</strong></div>
                  <div className="summary-card"><span>COMPONENTES</span><strong>{enabledComponents} módulos <i>{enabledLibraries} librerías</i></strong></div>
                </div>
                <div className="review-checklist">
                  <div><CheckCircle2 size={17} /><span><strong>Validación previa</strong><small>Compatibilidad y configuración del proyecto</small></span><span className={`check-state ${validatedConfig === fingerprint ? 'done' : ''}`}>{validatedConfig === fingerprint ? 'VALIDADO' : 'PENDIENTE'}</span></div>
                  <div><Box size={17} /><span><strong>Proyecto fuente</strong><small>Generación del código Java y archivos de build</small></span><span className={`check-state ${projectId ? 'done' : ''}`}>{projectId ? 'GENERADO' : 'PENDIENTE'}</span></div>
                  <div><Hammer size={17} /><span><strong>Compilación</strong><small>Build local y verificación del JAR</small></span><span className="check-state">OPCIONAL</span></div>
                  <div><Download size={17} /><span><strong>Exportación</strong><small>Paquete ZIP del proyecto</small></span><span className="check-state">OPCIONAL</span></div>
                </div>
                {!hasDesktopBridge && <div className="browser-warning"><TerminalSquare size={18} /><div><strong>El motor local se conecta desde Electron.</strong><span>La vista de navegador sirve para configurar; abre la app de escritorio para validar, generar, compilar y exportar.</span></div></div>}
                {hasDesktopBridge && !engineStatus.loading && !engineStatus.available && <div className="browser-warning"><CircleHelp size={18} /><div><strong>No se pudo iniciar el motor Rust.</strong><span>{engineStatus.error || 'Comprueba que vibemc esté compilado o configura VIBEMC_ENGINE_PATH.'}</span></div></div>}
                {projectDirectory && <div className="project-location"><FileCode2 size={16} /><span>Proyecto generado en <strong>{projectDirectory}</strong></span></div>}
                {report && (
                  <div className={`operation-report ${report.kind}`} role="status" aria-live="polite">
                    <div className="report-heading">{report.kind === 'success' ? <CheckCircle2 size={17} /> : <CircleHelp size={17} />}<strong>{report.title}</strong></div>
                    {report.output && <pre>{report.output}</pre>}
                  </div>
                )}
                <div className="action-grid">
                  <button type="button" className="action-card" disabled={Boolean(busy)} onClick={validateProject}>
                    {busy === 'validate' ? <LoaderCircle className="spin" size={19} /> : <ShieldCheck size={19} />}
                    <span><strong>Validar compatibilidad</strong><small>Comprueba el registro antes de generar</small></span><ArrowRight size={16} />
                  </button>
                  <button type="button" className="action-card primary-action" disabled={Boolean(busy) || validatedConfig !== fingerprint} onClick={generateProject}>
                    {busy === 'generate' ? <LoaderCircle className="spin" size={19} /> : <Sparkles size={19} />}
                    <span><strong>{projectId ? 'Generar de nuevo' : 'Generar proyecto'}</strong><small>{validatedConfig === fingerprint ? 'Elige una carpeta desde el diálogo nativo' : 'Valida la configuración para continuar'}</small></span><ArrowRight size={16} />
                  </button>
                  <button type="button" className="action-card" disabled={Boolean(busy) || !projectId} onClick={() => runAction('build', () => window.vibemc.buildProject(projectId))}>
                    {busy === 'build' ? <LoaderCircle className="spin" size={19} /> : <Hammer size={19} />}
                    <span><strong>Compilar y verificar JAR</strong><small>Ejecuta Gradle o Maven localmente</small></span><ArrowRight size={16} />
                  </button>
                  <button type="button" className="action-card" disabled={Boolean(busy) || !projectId} onClick={() => runAction('export', () => window.vibemc.exportProject(projectId))}>
                    {busy === 'export' ? <LoaderCircle className="spin" size={19} /> : <Download size={19} />}
                    <span><strong>Exportar como ZIP</strong><small>Elige el destino con el diálogo del sistema</small></span><ArrowRight size={16} />
                  </button>
                </div>
              </div>
            )}

            <footer className="form-footer">
              <div className="autosave"><span className="autosave-dot" /> Borrador guardado en este equipo</div>
              <div className="footer-actions">
                {step > 0 && <button type="button" className="button-secondary" disabled={Boolean(busy)} onClick={() => setStep((current) => current - 1)}><ArrowLeft size={16} /> Atrás</button>}
                {step < steps.length - 1 && <button type="button" className="button-primary" disabled={Boolean(busy)} onClick={advance}>Continuar <ArrowRight size={16} /></button>}
              </div>
            </footer>
          </form>

          <div className="content-foot"><span>VibeMC <b>·</b> Generador local de plugins Minecraft</span><span>Configuración guardada localmente</span></div>
        </div>
      </section>
    </main>
  );
}

export default App;
