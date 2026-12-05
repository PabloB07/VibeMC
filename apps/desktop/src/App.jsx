import { useEffect, useMemo, useRef, useState } from 'react';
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
  FolderOpen,
  Hammer,
  Layers3,
  LoaderCircle,
  PackageCheck,
  RefreshCw,
  Save,
  Server,
  ShieldCheck,
  Sparkles,
  TerminalSquare,
  Upload,
  WandSparkles,
  X,
} from 'lucide-react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import AssistantPanel from './components/assistant-panel';
import { Progress } from '@/components/ui/progress';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import {
  componentOptions,
  defaultValues,
  getMinecraftVersionOptions,
  libraryOptions,
  projectSchema,
  toProjectConfig,
  utilityOptions,
} from './lib/projectConfig';
import { withActionableAdvice } from './lib/actionableErrors';
import { useProjectStore } from './store';
import vibemcLogo from './assets/vibemc-logo-transparent.png';
import paperIcon from './assets/platform-icons/paper-logo.png';
import foliaIcon from './assets/platform-icons/folia-logo.png';
import purpurIcon from './assets/platform-icons/purpur.svg';
import leafIcon from './assets/platform-icons/leaf.png';
import spigotIcon from './assets/platform-icons/spigot-og.png';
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
  ['architecture', 'components', 'utils', 'libraries', 'database_driver', 'cache_backend'],
  [],
];

const platforms = [
  ['paper', 'Paper', 'La plataforma más extendida.', paperIcon],
  ['folia', 'Folia', 'Multihilo con regiones.', foliaIcon],
  ['purpur', 'Purpur', 'Fork con opciones adicionales.', purpurIcon],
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
  return <Input {...register(name)} name={name} type={type} placeholder={placeholder} {...props} />;
}

function PlatformMark({ src, title }) {
  const [available, setAvailable] = useState(true);

  return (
    <span className="platform-mark" aria-hidden="true">
      {available ? <img src={src} alt="" onError={() => setAvailable(false)} /> : <span>{title.charAt(0)}</span>}
    </span>
  );
}

function ToggleCard({ checked, onCheckedChange, title, description, compact = false }) {
  return (
    <div
      className={`toggle-card ${compact ? 'toggle-card-compact' : ''}`}
      onClick={() => onCheckedChange(!checked)}
    >
      <Checkbox
        className="toggle-indicator"
        checked={checked}
        aria-label={title}
      />
      <span className="toggle-copy">
        <span className="toggle-title">{title}</span>
        {description && <span className="toggle-description">{description}</span>}
      </span>
    </div>
  );
}

function App() {
  const savedConfig = useProjectStore((state) => state.config);
  const setConfig = useProjectStore((state) => state.setConfig);
  const createdProjects = useProjectStore((state) => state.createdProjects);
  const addCreatedProject = useProjectStore((state) => state.addCreatedProject);
  const updateCreatedProjectDirectory = useProjectStore((state) => state.updateCreatedProjectDirectory);
  const hasDesktopBridge = Boolean(window.vibemc);
  const [step, setStep] = useState(0);
  const [validatedConfig, setValidatedConfig] = useState('');
  const [projectId, setProjectId] = useState(null);
  const [projectDirectory, setProjectDirectory] = useState('');
  const [busy, setBusy] = useState('');
  const [report, setReport] = useState(null);
  const [compatibilityRegistry, setCompatibilityRegistry] = useState(null);
  const [registryError, setRegistryError] = useState('');
  const [activeOperationId, setActiveOperationId] = useState(null);
  const [liveOutput, setLiveOutput] = useState('');
  const activeOperationIdRef = useRef(null);
  const [toolchainStatus, setToolchainStatus] = useState({
    loading: hasDesktopBridge,
    error: '',
    java: null,
    gradle: null,
    maven: null,
  });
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
    reset,
    setValue,
    formState: { errors },
  } = useForm({
    resolver: zodResolver(projectSchema),
    defaultValues: savedConfig || defaultValues,
    mode: 'onTouched',
  });
  const values = useWatch({ control });
  const projectConfig = useMemo(() => toProjectConfig(values), [values]);
  const fingerprint = useMemo(() => JSON.stringify(projectConfig), [projectConfig]);
  const minecraftVersions = useMemo(
    () => compatibilityRegistry
      ? getMinecraftVersionOptions(compatibilityRegistry, values.platform, values.java_version)
      : [],
    [compatibilityRegistry, values.platform, values.java_version],
  );

  useEffect(() => {
    let active = true;
    import('../../../generator/compatibility/registry.json')
      .then(({ default: registry }) => {
        if (active) setCompatibilityRegistry(registry);
      })
      .catch((error) => {
        if (active) {
          setRegistryError(error instanceof Error ? error.message : String(error));
        }
      });
    return () => { active = false; };
  }, []);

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

  useEffect(() => {
    if (!window.vibemc) return undefined;
    let active = true;
    window.vibemc.getToolchainStatus()
      .then((status) => {
        if (active) setToolchainStatus({ loading: false, error: '', ...status });
      })
      .catch((error) => {
        if (active) {
          setToolchainStatus({
            loading: false,
            error: error instanceof Error ? error.message : String(error),
            java: null,
            gradle: null,
            maven: null,
          });
        }
      });
    return () => { active = false; };
  }, []);

  useEffect(() => {
    if (!window.vibemc) return undefined;
    return window.vibemc.onOperationOutput(({ operationId, text }) => {
      if (operationId !== activeOperationIdRef.current) return;
      setLiveOutput((current) => `${current}${text}`.slice(-200_000));
    });
  }, []);

  function saveDraft() {
    setConfig({ ...defaultValues, ...getValues() });
    setValidatedConfig('');
    setProjectId(null);
    setProjectDirectory('');
  }

  function updateValue(name, value) {
    setValue(name, value, { shouldDirty: true, shouldValidate: true });
    saveDraft();
  }

  function updateTarget(name, value) {
    setValue(name, value, { shouldDirty: true, shouldValidate: true });
    const platform = name === 'platform' ? value : getValues('platform');
    const javaVersion = name === 'java_version' ? value : getValues('java_version');
    const options = getMinecraftVersionOptions(compatibilityRegistry, platform, javaVersion);
    const currentVersion = getValues('minecraft_version');
    if (
      options.length > 0
      && !options.some(({ version }) => version === currentVersion)
    ) {
      setValue('minecraft_version', options[0].version, {
        shouldDirty: true,
        shouldValidate: true,
      });
    }
    saveDraft();
  }

  async function advance() {
    const valid = await trigger(fieldsByStep[step], { shouldFocus: true });
    if (valid) setStep((current) => Math.min(current + 1, steps.length - 1));
  }

  async function runAction(label, action) {
    const cancellable = ['validate', 'generate', 'build', 'export', 'repair-tools'].includes(label);
    const operationId = cancellable && window.vibemc ? window.crypto.randomUUID() : null;
    activeOperationIdRef.current = operationId;
    setActiveOperationId(operationId);
    setLiveOutput('');
    setBusy(label);
    setReport(null);
    try {
      const result = await action(operationId);
      if (result?.cancelled) {
        setReport({ kind: 'info', title: 'Acción cancelada', output: '' });
      } else if (result?.ok) {
        const validationHasWarnings = label === 'validate'
          && result.output?.includes('Estado: APROBADO CON ADVERTENCIAS');
        setReport({
          kind: 'success',
          title: label === 'validate'
            ? validationHasWarnings
              ? 'Verificación aprobada con advertencias'
              : 'Verificación completada'
            : 'Operación completada',
          output: [result.output, result.warning].filter(Boolean).join('\n\n'),
        });
        return result;
      } else {
        setReport({
          kind: 'error',
          title: label === 'validate' ? 'Verificación bloqueada' : 'La operación no pudo completarse',
          output: withActionableAdvice(result?.output || 'El proceso terminó sin salida adicional.'),
        });
      }
      return result;
    } catch (error) {
      setReport({
        kind: 'error',
        title: label === 'validate' ? 'No se pudo ejecutar la verificación' : 'No se pudo completar la operación',
        output: withActionableAdvice(error instanceof Error ? error.message : String(error)),
      });
      return null;
    } finally {
      activeOperationIdRef.current = null;
      setActiveOperationId(null);
      setBusy('');
    }
  }

  async function cancelAction() {
    if (!activeOperationId || !window.vibemc) return;
    try {
      const result = await window.vibemc.cancelOperation(activeOperationId);
      if (!result.cancelled) {
        setReport({
          kind: 'info',
          title: 'No hay un proceso activo que cancelar',
          output: 'La operación puede estar esperando un diálogo del sistema.',
        });
      }
    } catch (error) {
      setReport({
        kind: 'error',
        title: 'No se pudo cancelar la operación',
        output: error instanceof Error ? error.message : String(error),
      });
    }
  }

  async function validateProject() {
    const valid = await trigger(undefined, { shouldFocus: true });
    if (!valid) {
      setReport({ kind: 'error', title: 'Revisa los datos del proyecto', output: 'Hay campos requeridos o con formato incorrecto.' });
      return;
    }
    const result = await runAction('validate', (operationId) => {
      if (!window.vibemc) throw new Error('Abre VibeMC como aplicación de escritorio para conectar el motor Rust.');
      return window.vibemc.validateConfig(toProjectConfig(getValues()), operationId);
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
    const result = await runAction('generate', (operationId) => {
      if (!window.vibemc) throw new Error('Abre VibeMC como aplicación de escritorio para conectar el motor Rust.');
      return window.vibemc.generateProject(toProjectConfig(getValues()), getValues(), operationId);
    });
    if (result?.projectDirectory) setProjectDirectory(result.projectDirectory);
    if (result?.ok) {
      setProjectId(result.projectId);
      setValidatedConfig(fingerprint);
      if (result.projectId && result.projectDirectory) {
        const config = toProjectConfig(getValues());
        const configValues = JSON.parse(JSON.stringify(getValues()));
        addCreatedProject({
          projectId: result.projectId,
          name: config.name,
          platform: config.platform,
          minecraftVersion: config.minecraft_version,
          buildSystem: config.build.system,
          projectDirectory: result.projectDirectory,
          createdAt: result.createdAt || new Date().toISOString(),
          configValues,
        });
      }
    }
  }

  async function reopenProject(project) {
    const result = await runAction('restore', () => {
      if (!window.vibemc) throw new Error('Abre VibeMC como aplicación de escritorio para reabrir proyectos.');
      return window.vibemc.restoreProject(
        project.projectId,
        project.projectDirectory,
        project.configValues,
      );
    });
    if (!result?.ok) return;

    const fallbackPlatform = project.platform === 'pufferfish' ? 'paper' : project.platform;
    const fallbackValues = {
      ...defaultValues,
      name: project.name || defaultValues.name,
      platform: fallbackPlatform || defaultValues.platform,
      minecraft_version: project.minecraftVersion || defaultValues.minecraft_version,
      build_system: project.buildSystem === 'maven' ? 'maven' : 'gradle_kotlin_dsl',
    };
    const candidateValues = result.configValues || project.configValues || fallbackValues;
    const parsed = projectSchema.safeParse({ ...defaultValues, ...candidateValues });
    if (!parsed.success) {
      setReport({
        kind: 'error',
        title: 'La configuración del proyecto no se pudo restaurar',
        output: parsed.error.issues.map((issue) => `${issue.path.join('.')}: ${issue.message}`).join('\n'),
      });
      return;
    }

    reset(parsed.data);
    setConfig(parsed.data);
    setProjectId(project.projectId);
    setProjectDirectory(result.projectDirectory);
    setStep(3);
    setValidatedConfig(
      result.configValues || project.configValues
        ? JSON.stringify(toProjectConfig(parsed.data))
        : '',
    );
    if (result.projectDirectory !== project.projectDirectory) {
      updateCreatedProjectDirectory(project.projectId, result.projectDirectory);
    }
  }

  async function showProjectFolder(project) {
    const result = await runAction('open-folder', () => {
      if (!window.vibemc) throw new Error('Abre VibeMC como aplicación de escritorio para abrir carpetas.');
      return window.vibemc.openProjectFolder(
        project.projectId,
        project.projectDirectory,
        project.configValues,
      );
    });
    if (result?.ok && result.projectDirectory !== project.projectDirectory) {
      updateCreatedProjectDirectory(project.projectId, result.projectDirectory);
    }
  }

  async function refreshToolchains() {
    if (!window.vibemc) return null;
    const status = await window.vibemc.getToolchainStatus();
    setToolchainStatus({ loading: false, error: '', ...status });
    return status;
  }

  async function repairToolchains() {
    const result = await runAction('repair-tools', (operationId) => {
      if (!window.vibemc) throw new Error('Abre VibeMC como aplicación de escritorio para reparar herramientas.');
      return window.vibemc.repairToolchains(operationId);
    });
    if (result?.ok) {
      try {
        await refreshToolchains();
      } catch (error) {
        setToolchainStatus({
          loading: false,
          error: error instanceof Error ? error.message : String(error),
          java: null,
          gradle: null,
          maven: null,
        });
      }
    }
  }

  async function exportConfig() {
    await runAction('export-config', () => {
      if (!window.vibemc) throw new Error('Abre VibeMC como aplicación de escritorio para exportar configuraciones.');
      return window.vibemc.exportConfig(getValues());
    });
  }

  async function importConfig() {
    const result = await runAction('import-config', () => {
      if (!window.vibemc) throw new Error('Abre VibeMC como aplicación de escritorio para importar configuraciones.');
      return window.vibemc.importConfig();
    });
    if (!result?.ok) return;

    const parsed = projectSchema.safeParse(result.configValues);
    if (!parsed.success) {
      setReport({
        kind: 'error',
        title: 'La configuración no es válida para esta versión de VibeMC',
        output: parsed.error.issues.map((issue) => `${issue.path.join('.')}: ${issue.message}`).join('\n'),
      });
      return;
    }
    reset(parsed.data);
    setConfig(parsed.data);
    setStep(0);
    setProjectId(null);
    setProjectDirectory('');
    setValidatedConfig('');
  }

  async function downloadLogs() {
    if (!report?.output || !window.vibemc) return;
    await runAction('save-logs', () => window.vibemc.saveLogs(report.output));
  }

  async function buildProject() {
    await runAction('build', (operationId) => {
      if (!window.vibemc) throw new Error('Abre VibeMC como aplicación de escritorio para compilar proyectos.');
      return window.vibemc.buildProject(projectId, operationId);
    });
  }

  async function exportProject() {
    await runAction('export', (operationId) => {
      if (!window.vibemc) throw new Error('Abre VibeMC como aplicación de escritorio para exportar proyectos.');
      return window.vibemc.exportProject(projectId, operationId);
    });
  }

  const enabledComponents = Object.values(values.components || {}).filter(Boolean).length;
  const enabledLibraries = values.libraries?.length || 0;
  const currentStep = steps[step];
  const CurrentIcon = currentStep.icon;

  return (
    <TooltipProvider>
    <main className="app-shell dark">
      <aside className="sidebar">
        <div className="brand">
          <picture className="brand-picture">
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
              <Button
                type="button"
                key={item.title}
                variant="ghost"
                className={`step-link ${active ? 'active' : ''} ${complete ? 'complete' : ''}`}
                onClick={() => index < step && setStep(index)}
                aria-current={active ? 'step' : undefined}
                disabled={index > step || Boolean(busy)}
              >
                <span className="step-icon">{complete ? <Check size={16} /> : <Icon size={17} />}</span>
                <span className="step-text"><strong>{item.title}</strong><small>{item.description}</small></span>
                {active && <ChevronRight className="step-arrow" size={16} />}
              </Button>
            );
          })}
        </nav>

        <section className="project-history" aria-label="Proyectos creados">
          <div className="project-history-heading">
            <h2>PROYECTOS CREADOS</h2>
            <span>{createdProjects.length}</span>
          </div>
          {createdProjects.length === 0 ? (
            <p className="project-history-empty">Aún no has creado proyectos.</p>
          ) : (
            <ul className="project-history-list">
              {createdProjects.map((project) => {
                const platformName = platforms.find(([id]) => id === project.platform)?.[1] || project.platform;
                return (
                  <li className="project-history-item" key={project.projectId} title={project.projectDirectory}>
                    <span className="project-history-icon"><FileCode2 size={15} /></span>
                    <span className="project-history-details">
                      <strong>{project.name}</strong>
                      <small>{platformName} · MC {project.minecraftVersion}</small>
                      <small className="project-history-path">{project.projectDirectory}</small>
                    </span>
                    <time dateTime={project.createdAt}>
                      {new Intl.DateTimeFormat('es-ES', { day: '2-digit', month: 'short' }).format(new Date(project.createdAt))}
                    </time>
                    <span className="project-history-actions">
                      <Button
                        type="button"
                        variant="ghost"
                        size="icon"
                        className="history-action"
                        aria-label={`Reabrir ${project.name}`}
                        title="Reabrir proyecto"
                        disabled={Boolean(busy)}
                        onClick={() => reopenProject(project)}
                      >
                        <FileCode2 size={14} />
                      </Button>
                      <Button
                        type="button"
                        variant="ghost"
                        size="icon"
                        className="history-action"
                        aria-label={`Abrir carpeta de ${project.name}`}
                        title="Abrir carpeta"
                        disabled={Boolean(busy)}
                        onClick={() => showProjectFolder(project)}
                      >
                        <FolderOpen size={14} />
                      </Button>
                    </span>
                  </li>
                );
              })}
            </ul>
          )}
        </section>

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
            <Badge variant="outline" className="local-badge"><span /> LOCAL</Badge>
            <Tooltip>
              <TooltipTrigger asChild>
                <Button type="button" variant="ghost" size="icon" className="help-button" aria-label="Ayuda sobre VibeMC"><CircleHelp size={18} /></Button>
              </TooltipTrigger>
              <TooltipContent>El motor valida la compatibilidad con los registros incluidos.</TooltipContent>
            </Tooltip>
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

          <Progress className="wizard-progress" value={((step + 1) / steps.length) * 100} aria-label={`Paso ${step + 1} de 4`} />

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
                    <Textarea {...register('description')} rows="3" placeholder="¿Qué hace tu plugin?" />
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
                      <input
                        type="radio"
                        value={id}
                        {...register('platform')}
                        onChange={() => updateTarget('platform', id)}
                      />
                      <PlatformMark src={icon} title={title} />
                      <span className="platform-title">{title}</span>
                      <span className="platform-description">{description}</span>
                      {values.platform === id && <CheckCircle2 className="platform-check" size={17} />}
                    </label>
                  ))}
                </div>
                <div className="form-grid platform-fields">
                  <Field
                    label="Versión de Minecraft"
                    hint={!compatibilityRegistry
                      ? registryError
                        ? `No se pudo cargar el registro de versiones: ${registryError}`
                        : 'Cargando versiones...'
                      : minecraftVersions.length > 0
                      ? `${minecraftVersions.length} versiones compatibles con Java ${values.java_version === 'java25' ? 25 : 21}${minecraftVersions.some(({ javaMinimumInferred }) => javaMinimumInferred) ? '. En algunos forks, el mínimo se infiere del mínimo Java de la versión equivalente en PaperMC.' : '.'}`
                      : 'El registro no tiene un mínimo Java verificado o inferible para esta plataforma; el motor bloqueará la validación.'}
                    error={errors.minecraft_version?.message}
                  >
                    <Select
                      value={values.minecraft_version}
                      onValueChange={(value) => updateValue('minecraft_version', value)}
                      disabled={!compatibilityRegistry || minecraftVersions.length === 0}
                    >
                      <SelectTrigger aria-label="Versión de Minecraft">
                        <SelectValue placeholder="Selecciona una versión" />
                      </SelectTrigger>
                      <SelectContent>
                        {compatibilityRegistry
                          && values.minecraft_version
                          && !minecraftVersions.some(({ version }) => version === values.minecraft_version) && (
                          <SelectItem value={values.minecraft_version} disabled>
                            {values.minecraft_version} · mínimo Java sin verificar
                          </SelectItem>
                        )}
                        {minecraftVersions.map(({ version, javaMinimum, javaMinimumInferred }) => (
                          <SelectItem key={version} value={version}>
                            {version} · Java {javaMinimum}+{javaMinimumInferred ? ' (inferido)' : ''}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  </Field>
                  <Field label="Versión de Java" hint="Java 21 y 25 LTS">
                    <Select value={values.java_version} onValueChange={(value) => updateTarget('java_version', value)}>
                      <SelectTrigger aria-label="Versión de Java"><SelectValue /></SelectTrigger>
                      <SelectContent>
                        <SelectItem value="java21">Java 21 · LTS</SelectItem>
                        <SelectItem value="java25">Java 25 · LTS</SelectItem>
                      </SelectContent>
                    </Select>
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
                    <ToggleCard key={id} checked={Boolean(values.components?.[id])} onCheckedChange={(checked) => updateValue(`components.${id}`, checked === true)} title={title} description={description} />
                  ))}
                </div>
                <div className="section-divider" />
                <div className="section-title section-title-small"><span className="section-number">02</span><div><h2>Utilidades</h2><p>Helpers opcionales para tareas comunes.</p></div></div>
                <div className="utility-grid">
                  {utilityOptions.map(([id, title]) => <ToggleCard key={id} checked={Boolean(values.utils?.[id])} onCheckedChange={(checked) => updateValue(`utils.${id}`, checked === true)} title={title} compact />)}
                </div>
                <div className="section-divider" />
                <div className="section-title section-title-small">
                  <span className="section-number">03</span>
                  <div><h2>Arquitectura</h2><p>Elige la estructura del código generado.</p></div>
                </div>
                <div className="architecture-grid">
                  {[
                    ['single_module', 'Módulo único', 'Proyecto simple con plugin y utilidades juntos.'],
                    ['multi_module', 'Multi-módulo', 'API pública separada de la implementación del plugin.'],
                    ['nms', 'NMS · un módulo', 'Paperweight y acceso a internals para una versión concreta.'],
                    ['multi_module_nms', 'Multi-módulo + NMS', 'API reutilizable más plugin con internals de Paper.'],
                  ].map(([id, title, description]) => (
                    <label className={`architecture-card ${values.architecture === id ? 'selected' : ''}`} key={id}>
                      <input
                        type="radio"
                        name="architecture"
                        value={id}
                        checked={values.architecture === id}
                        onChange={() => {
                          setValue('architecture', id, { shouldDirty: true, shouldValidate: true });
                          if (id === 'nms' || id === 'multi_module_nms') {
                            setValue('build_system', 'gradle_kotlin_dsl', { shouldDirty: true, shouldValidate: true });
                          }
                          saveDraft();
                        }}
                      />
                      <span><strong>{title}</strong><small>{description}</small></span>
                      {values.architecture === id && <CheckCircle2 size={16} className="choice-check" />}
                    </label>
                  ))}
                </div>
                {(values.architecture === 'nms' || values.architecture === 'multi_module_nms') && (
                  <div className="inline-note"><ShieldCheck size={16} /><span>NMS usa Paperweight Userdev y solo está disponible para versiones con dev bundle verificado (Paper/Folia). Gradle se selecciona automáticamente; la validación confirmará la release exacta.</span></div>
                )}
                <div className="section-divider" />
                <div className="section-title section-title-small"><span className="section-number">04</span><div><h2>Base de datos y caché</h2><p>Elige la infraestructura del plugin generado.</p></div></div>
                <div className="form-grid">
                  <Field label="Base de datos">
                    <Select value={values.database_driver} onValueChange={(value) => updateValue('database_driver', value)}>
                      <SelectTrigger aria-label="Base de datos"><SelectValue /></SelectTrigger>
                      <SelectContent>
                        <SelectItem value="none">Ninguna</SelectItem>
                        <SelectItem value="sqlite">SQLite</SelectItem>
                        <SelectItem value="mysql">MySQL</SelectItem>
                        <SelectItem value="postgres">PostgreSQL</SelectItem>
                      </SelectContent>
                    </Select>
                  </Field>
                  <Field label="Caché">
                    <Select value={values.cache_backend} onValueChange={(value) => updateValue('cache_backend', value)}>
                      <SelectTrigger aria-label="Caché"><SelectValue /></SelectTrigger>
                      <SelectContent>
                        <SelectItem value="none">Ninguna</SelectItem>
                        <SelectItem value="in_memory">En memoria</SelectItem>
                        <SelectItem value="redis">Redis</SelectItem>
                      </SelectContent>
                    </Select>
                  </Field>
                </div>
                {(values.database_driver !== 'none' || values.cache_backend !== 'none') && (
                  <div className="inline-note"><ShieldCheck size={16} /><span>Las credenciales no se escriben en el código generado; configura variables de entorno en tu servidor.</span></div>
                )}
                <div className="section-divider" />
                <div className="section-title section-title-small"><span className="section-number">05</span><div><h2>Librerías</h2><p>Selecciona dependencias opcionales reconocidas por el registro del motor.</p></div><span className="count-chip">{enabledLibraries} elegidas</span></div>
                <div className="library-grid">
                  {libraryOptions.map(([id, title]) => (
                    <div
                      className={`library-chip ${values.libraries?.includes(id) ? 'selected' : ''}`}
                      key={id}
                      onClick={() => {
                        const currentLibraries = values.libraries || [];
                        updateValue('libraries', values.libraries?.includes(id)
                          ? currentLibraries.filter((library) => library !== id)
                          : [...currentLibraries, id]);
                      }}
                    >
                      <Checkbox
                        checked={values.libraries?.includes(id) || false}
                        aria-label={title}
                      />
                      <span className="library-dot" />{title}
                    </div>
                  ))}
                </div>
              </div>
            )}

            {step === 3 && (
              <div className="form-section review-section">
                <div className="configuration-actions">
                  <Button type="button" variant="outline" disabled={Boolean(busy) || !hasDesktopBridge} onClick={importConfig}>
                    <Upload size={15} /> Importar configuración
                  </Button>
                  <Button type="button" variant="outline" disabled={Boolean(busy) || !hasDesktopBridge} onClick={exportConfig}>
                    <Download size={15} /> Exportar configuración
                  </Button>
                </div>
                <div className="review-hero">
                  <div className="review-icon"><WandSparkles size={23} /></div>
                  <div><span className="review-kicker">RESUMEN DE CONFIGURACIÓN</span><h2>{values.name || 'Nuevo plugin'}</h2><p>{values.description || 'Sin descripción'}</p></div>
                </div>
                <div className="summary-grid">
                  <Card className="summary-card"><span>PLATAFORMA</span><strong>{platforms.find(([id]) => id === values.platform)?.[1]} <i>{values.minecraft_version}</i></strong></Card>
                  <Card className="summary-card"><span>JAVA · BUILD</span><strong>{values.java_version === 'java25' ? 'Java 25' : 'Java 21'} <i>{values.build_system === 'maven' ? 'Maven' : 'Gradle Kotlin DSL'}</i></strong></Card>
                  <Card className="summary-card"><span>PAQUETE</span><strong className="mono-value">{values.package}</strong></Card>
                  <Card className="summary-card"><span>COMPONENTES</span><strong>{enabledComponents} módulos <i>{enabledLibraries} librerías</i></strong></Card>
                  <Card className="summary-card"><span>ARQUITECTURA</span><strong>{({
                    single_module: 'Módulo único',
                    multi_module: 'Multi-módulo',
                    nms: 'NMS · un módulo',
                    multi_module_nms: 'Multi-módulo + NMS',
                  })[values.architecture]}</strong></Card>
                </div>
                <div className="review-checklist">
                  <div><CheckCircle2 size={17} /><span><strong>Validación previa</strong><small>Compatibilidad y configuración del proyecto</small></span><span className={`check-state ${validatedConfig === fingerprint ? 'done' : ''}`}>{validatedConfig === fingerprint ? 'VALIDADO' : 'PENDIENTE'}</span></div>
                  <div><Box size={17} /><span><strong>Proyecto fuente</strong><small>Generación del código Java y archivos de build</small></span><span className={`check-state ${projectId ? 'done' : ''}`}>{projectId ? 'GENERADO' : 'PENDIENTE'}</span></div>
                  <div><Hammer size={17} /><span><strong>Compilación</strong><small>Build local y verificación del JAR</small></span><span className="check-state">OPCIONAL</span></div>
                  <div><Download size={17} /><span><strong>Exportación</strong><small>Paquete ZIP del proyecto</small></span><span className="check-state">OPCIONAL</span></div>
                </div>
                {!hasDesktopBridge && <div className="browser-warning"><TerminalSquare size={18} /><div><strong>El motor local se conecta desde Electron.</strong><span>La vista de navegador sirve para configurar; abre la app de escritorio para validar, generar, compilar y exportar.</span></div></div>}
                {hasDesktopBridge && !engineStatus.loading && !engineStatus.available && <div className="browser-warning"><CircleHelp size={18} /><div><strong>No se pudo iniciar el motor Rust.</strong><span>{engineStatus.error || 'Comprueba que vibemc esté compilado o configura VIBEMC_ENGINE_PATH.'}</span></div></div>}
                {hasDesktopBridge && (
                  <section className="toolchain-panel" aria-label="Entorno de compilación">
                    <div className="toolchain-heading">
                      <div><h3>Entorno de compilación</h3><p>Java, Gradle y Maven detectados localmente.</p></div>
                      <Button type="button" variant="ghost" size="icon" aria-label="Actualizar herramientas" title="Actualizar" disabled={Boolean(busy) || toolchainStatus.loading} onClick={() => refreshToolchains().catch((error) => setToolchainStatus((current) => ({ ...current, loading: false, error: error.message })))}>
                        <RefreshCw size={15} className={toolchainStatus.loading ? 'spin' : ''} />
                      </Button>
                    </div>
                    <div className="toolchain-list">
                      {[
                        ['Java + JDK', toolchainStatus.java],
                        ['Gradle', toolchainStatus.gradle],
                        ['Maven', toolchainStatus.maven],
                      ].map(([label, status]) => (
                        <div className="toolchain-item" key={label}>
                          <span className={`status-dot ${status?.available ? 'online' : ''}`} />
                          <span><strong>{label}</strong><small>{toolchainStatus.loading ? 'Comprobando…' : status?.available ? `${status.version || 'Disponible'}${status.path ? ` · ${status.path}` : ''}` : status?.error || 'No detectado'}</small></span>
                        </div>
                      ))}
                    </div>
                    {toolchainStatus.error && <p className="toolchain-error">{toolchainStatus.error}</p>}
                    <Button type="button" variant="outline" className="toolchain-repair" disabled={Boolean(busy) || toolchainStatus.loading} onClick={repairToolchains}>
                      {busy === 'repair-tools' ? <LoaderCircle size={15} className="spin" /> : <Hammer size={15} />}
                      Instalar / reparar herramientas
                    </Button>
                  </section>
                )}
                {projectDirectory && <div className="project-location"><FileCode2 size={16} /><span>Proyecto generado en <strong>{projectDirectory}</strong></span></div>}
                <AssistantPanel
                  configValues={values}
                  hasDesktopBridge={hasDesktopBridge}
                  projectId={projectId}
                  onApplied={(count) => setReport({
                    kind: 'success',
                    title: 'Código aplicado al proyecto',
                    output: `${count} archivo${count === 1 ? '' : 's'} actualizado${count === 1 ? '' : 's'}. Compílalo para verificar la propuesta.`,
                  })}
                />
                {Boolean(busy) && (
                  <section className="live-operation" aria-live="polite">
                    <div className="live-operation-heading">
                      <span><LoaderCircle size={15} className="spin" /><strong>{busy === 'generate' ? 'Generando proyecto' : busy === 'validate' ? 'Validando configuración' : busy === 'build' ? 'Compilando proyecto' : busy === 'export' ? 'Exportando proyecto' : busy === 'repair-tools' ? 'Instalando herramientas' : 'Procesando'}</strong></span>
                      {activeOperationId && <Button type="button" variant="outline" size="sm" onClick={cancelAction}><X size={14} /> Cancelar</Button>}
                    </div>
                    <pre>{liveOutput || 'Esperando salida del proceso…'}</pre>
                  </section>
                )}
                {report && (
                  <div className={`operation-report ${report.kind}`} role="status" aria-live="polite">
                    <div className="report-heading">{report.kind === 'success' ? <CheckCircle2 size={17} /> : <CircleHelp size={17} />}<strong>{report.title}</strong></div>
                    {report.output && <pre>{report.output}</pre>}
                    {report.output && hasDesktopBridge && <Button type="button" variant="ghost" size="sm" className="save-log-button" disabled={Boolean(busy)} onClick={downloadLogs}><Save size={14} /> Guardar registro</Button>}
                  </div>
                )}
                <div className="action-grid">
                  <Button type="button" variant="outline" className="action-card" disabled={Boolean(busy)} onClick={validateProject}>
                    {busy === 'validate' ? <LoaderCircle className="spin" size={19} /> : <ShieldCheck size={19} />}
                    <span><strong>Validar compatibilidad</strong><small>Comprueba el registro antes de generar</small></span><ArrowRight size={16} />
                  </Button>
                  <Button type="button" variant="default" className="action-card primary-action" disabled={Boolean(busy) || validatedConfig !== fingerprint} onClick={generateProject}>
                    {busy === 'generate' ? <LoaderCircle className="spin" size={19} /> : <Sparkles size={19} />}
                    <span><strong>{projectId ? 'Generar de nuevo' : 'Generar proyecto'}</strong><small>{validatedConfig === fingerprint ? 'Elige una carpeta desde el diálogo nativo' : 'Valida la configuración para continuar'}</small></span><ArrowRight size={16} />
                  </Button>
                  <Button type="button" variant="outline" className="action-card" disabled={Boolean(busy) || !projectId} onClick={buildProject}>
                    {busy === 'build' ? <LoaderCircle className="spin" size={19} /> : <Hammer size={19} />}
                    <span><strong>Compilar y verificar JAR</strong><small>Ejecuta Gradle o Maven localmente</small></span><ArrowRight size={16} />
                  </Button>
                  <Button type="button" variant="outline" className="action-card" disabled={Boolean(busy) || !projectId} onClick={exportProject}>
                    {busy === 'export' ? <LoaderCircle className="spin" size={19} /> : <Download size={19} />}
                    <span><strong>Exportar como ZIP</strong><small>Elige el destino con el diálogo del sistema</small></span><ArrowRight size={16} />
                  </Button>
                </div>
              </div>
            )}

            <footer className="form-footer">
              <div className="autosave"><span className="autosave-dot" /> Borrador guardado en este equipo</div>
              <div className="footer-actions">
                {step > 0 && <Button type="button" variant="outline" className="button-secondary" disabled={Boolean(busy)} onClick={() => setStep((current) => current - 1)}><ArrowLeft size={16} /> Atrás</Button>}
                {step < steps.length - 1 && <Button type="button" variant="default" className="button-primary" disabled={Boolean(busy)} onClick={advance}>Continuar <ArrowRight size={16} /></Button>}
              </div>
            </footer>
          </form>

          <div className="content-foot"><span>VibeMC <b>·</b> Generador local de plugins Minecraft</span><span>Configuración guardada localmente</span></div>
        </div>
      </section>
    </main>
    </TooltipProvider>
  );
}

export default App;
