import { useEffect, useRef, useState } from 'react';
import { Check, CircleHelp, Code2, ExternalLink, LoaderCircle, LogIn, LogOut, Save, Sparkles } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';

function wait(milliseconds) {
  return new Promise((resolve) => setTimeout(resolve, milliseconds));
}

export default function AssistantPanel({
  configValues,
  hasDesktopBridge,
  onApplied,
  projectId,
}) {
  const [apiBaseUrl, setApiBaseUrl] = useState('http://127.0.0.1:8080');
  const [user, setUser] = useState(null);
  const [apiError, setApiError] = useState('');
  const [authError, setAuthError] = useState('');
  const [loading, setLoading] = useState(hasDesktopBridge);
  const [savingUrl, setSavingUrl] = useState(false);
  const [operation, setOperation] = useState('');
  const [oauthFlow, setOauthFlow] = useState(null);
  const [prompt, setPrompt] = useState('');
  const [consent, setConsent] = useState(false);
  const [proposal, setProposal] = useState(null);
  const [selectedPaths, setSelectedPaths] = useState([]);
  const oauthFlowRef = useRef(null);
  const oauthCancelledRef = useRef(false);

  useEffect(() => {
    if (!window.vibemc) return undefined;
    let active = true;
    window.vibemc.getAuthStatus()
      .then((status) => {
        if (!active) return;
        setApiBaseUrl(status.apiBaseUrl);
        setUser(status.user);
        setApiError(status.error || '');
      })
      .catch((error) => {
        if (active) setApiError(error instanceof Error ? error.message : String(error));
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
      oauthCancelledRef.current = true;
      if (oauthFlowRef.current) {
        window.vibemc.cancelGitHubOAuth(oauthFlowRef.current.flowId)
          .catch((error) => console.error('No se pudo cancelar el flujo OAuth de GitHub:', error));
      }
    };
  }, []);

  async function saveApiUrl() {
    setSavingUrl(true);
    setApiError('');
    setAuthError('');
    try {
      const saved = await window.vibemc.setApiBaseUrl(apiBaseUrl);
      setApiBaseUrl(saved.apiBaseUrl);
      setUser(null);
      setProposal(null);
    } catch (error) {
      setApiError(error instanceof Error ? error.message : String(error));
    } finally {
      setSavingUrl(false);
    }
  }

  async function startLogin() {
    setOperation('login');
    setAuthError('');
    oauthCancelledRef.current = false;
    try {
      const flow = await window.vibemc.startGitHubOAuth();
      oauthFlowRef.current = flow;
      setOauthFlow(flow);
      const deadline = Date.now() + flow.expiresIn * 1000;
      let interval = flow.interval;
      while (!oauthCancelledRef.current && Date.now() < deadline) {
        await wait(Math.max(interval, 1) * 1000);
        if (oauthCancelledRef.current) break;
        const status = await window.vibemc.pollGitHubOAuth(flow.flowId);
        if (status.status === 'authorized') {
          setUser(status.user);
          setOauthFlow(null);
          oauthFlowRef.current = null;
          if (!status.remembered) {
            setAuthError('Sesión activa solo hasta cerrar la app; el sistema no tiene almacenamiento seguro disponible.');
          }
          return;
        }
        interval = status.interval || interval;
      }
      if (!oauthCancelledRef.current) setAuthError('El código de inicio de sesión expiró. Inténtalo otra vez.');
    } catch (error) {
      if (!oauthCancelledRef.current) {
        setAuthError(error instanceof Error ? error.message : String(error));
      }
    } finally {
      oauthFlowRef.current = null;
      setOauthFlow(null);
      setOperation('');
    }
  }

  async function cancelLogin() {
    oauthCancelledRef.current = true;
    if (oauthFlowRef.current && window.vibemc) {
      try {
        await window.vibemc.cancelGitHubOAuth(oauthFlowRef.current.flowId);
      } catch (error) {
        setAuthError(error instanceof Error ? error.message : String(error));
      }
    }
    oauthFlowRef.current = null;
    setOauthFlow(null);
    setOperation('');
  }

  async function logout() {
    setOperation('logout');
    try {
      const result = await window.vibemc.logout();
      setUser(null);
      setProposal(null);
      setAuthError(result.warning || '');
    } catch (error) {
      setAuthError(error instanceof Error ? error.message : String(error));
    } finally {
      setOperation('');
    }
  }

  async function generateProposal() {
    setOperation('generate');
    setAuthError('');
    setProposal(null);
    try {
      const result = await window.vibemc.generateWithAssistant(projectId, prompt, configValues);
      setProposal(result);
      setSelectedPaths(result.edits.map((edit) => edit.path));
      setConsent(false);
    } catch (error) {
      setAuthError(error instanceof Error ? error.message : String(error));
    } finally {
      setOperation('');
    }
  }

  async function applyProposal() {
    const edits = proposal?.edits.filter((edit) => selectedPaths.includes(edit.path)) || [];
    if (edits.length === 0) return;
    setOperation('apply');
    setAuthError('');
    try {
      const result = await window.vibemc.applyAssistantEdits(projectId, edits);
      setProposal(null);
      setPrompt('');
      setSelectedPaths([]);
      onApplied(result.appliedCount);
    } catch (error) {
      setAuthError(error instanceof Error ? error.message : String(error));
    } finally {
      setOperation('');
    }
  }

  const busy = Boolean(operation);

  return (
    <section className="assistant-panel" aria-label="Asistente de código NVIDIA">
      <div className="assistant-heading">
        <div className="assistant-heading-icon"><Sparkles size={17} /></div>
        <div>
          <h3>Asistente de código · NVIDIA</h3>
          <p>Genera una propuesta con los componentes esenciales y el código de tu plugin.</p>
        </div>
      </div>

      <div className="assistant-api-setting">
        <label htmlFor="vibemc-api-url">API de VibeMC</label>
        <div>
          <Input
            id="vibemc-api-url"
            value={apiBaseUrl}
            onChange={(event) => setApiBaseUrl(event.target.value)}
            placeholder="http://127.0.0.1:8080 o https://api.ejemplo.com"
            disabled={!hasDesktopBridge || savingUrl || busy}
            autoComplete="url"
          />
          <Button type="button" variant="outline" aria-label="Guardar dirección de API" title="Guardar API" disabled={!hasDesktopBridge || savingUrl || busy} onClick={saveApiUrl}>
            {savingUrl ? <LoaderCircle size={15} className="spin" /> : <Save size={15} />}
          </Button>
        </div>
        <small>Local: http://127.0.0.1:8080. Las APIs remotas requieren HTTPS. NVIDIA_API_KEY se configura solo en el servidor.</small>
      </div>

      {!hasDesktopBridge && (
        <div className="assistant-notice"><CircleHelp size={15} /><span>Abre VibeMC Desktop para iniciar sesión y conectar con la API.</span></div>
      )}
      {hasDesktopBridge && loading && <p className="assistant-muted">Comprobando la sesión…</p>}
      {hasDesktopBridge && !loading && (
        <div className="assistant-account">
          {user ? (
            <>
              <span className="assistant-account-badge"><Check size={14} /> Conectado como <strong>{user.login}</strong></span>
              <Button type="button" variant="ghost" size="sm" disabled={busy} onClick={logout}>
                {operation === 'logout' ? <LoaderCircle size={14} className="spin" /> : <LogOut size={14} />}
                Cerrar sesión
              </Button>
            </>
          ) : oauthFlow ? (
            <div className="assistant-oauth-code">
              <div><ExternalLink size={15} /><span>Ingresa este código en GitHub:</span><strong>{oauthFlow.userCode}</strong></div>
              <Button type="button" variant="outline" size="sm" onClick={cancelLogin}>Cancelar</Button>
            </div>
          ) : (
            <Button type="button" variant="outline" className="assistant-login" disabled={busy} onClick={startLogin}>
              {operation === 'login' ? <LoaderCircle size={15} className="spin" /> : <LogIn size={15} />}
              Iniciar sesión con GitHub
            </Button>
          )}
        </div>
      )}

      {user && (
        <div className="assistant-compose">
          <label htmlFor="assistant-request">¿Qué código necesitas?</label>
          <Textarea
            id="assistant-request"
            rows={4}
            maxLength={4000}
            value={prompt}
            onChange={(event) => setPrompt(event.target.value)}
            placeholder="Ej. Agrega un comando /spawn con permiso y mensajes configurables."
            disabled={busy || !projectId}
          />
          <small>{projectId ? 'Usa la plataforma, versión, Java, librerías, componentes y utilidades seleccionados.' : 'Genera o reabre un proyecto antes de pedir código.'}</small>
          <label className="assistant-consent">
            <input
              type="checkbox"
              checked={consent}
              onChange={(event) => setConsent(event.target.checked)}
              disabled={busy}
            />
            <span>Entiendo que la petición y fuentes Java/descriptor se enviarán a la API de VibeMC y NVIDIA para generar la propuesta.</span>
          </label>
          <Button type="button" className="assistant-generate" disabled={!projectId || !prompt.trim() || !consent || busy} onClick={generateProposal}>
            {operation === 'generate' ? <LoaderCircle size={15} className="spin" /> : <Code2 size={15} />}
            Generar propuesta
          </Button>
        </div>
      )}

      {proposal && (
        <div className="assistant-proposal">
          <div className="assistant-proposal-summary"><strong>Propuesta para revisar</strong><p>{proposal.summary}</p></div>
          <div className="assistant-edits">
            {proposal.edits.map((edit) => {
              const checked = selectedPaths.includes(edit.path);
              return (
                <article className="assistant-edit" key={edit.path}>
                  <label>
                    <input
                      type="checkbox"
                      checked={checked}
                      disabled={busy}
                      onChange={(event) => setSelectedPaths((current) => (
                        event.target.checked
                          ? [...current, edit.path]
                          : current.filter((filePath) => filePath !== edit.path)
                      ))}
                    />
                    <span><strong>{edit.path}</strong><small>{edit.baseContent === null ? 'Archivo nuevo' : 'Reemplazo completo'}</small></span>
                  </label>
                  <details>
                    <summary>Revisar contenido ({edit.content.split('\n').length} líneas)</summary>
                    {edit.baseContent !== null && <><small>Contenido actual</small><pre>{edit.baseContent}</pre></>}
                    <small>Código propuesto</small>
                    <pre>{edit.content}</pre>
                  </details>
                </article>
              );
            })}
          </div>
          <div className="assistant-proposal-actions">
            <Button type="button" variant="outline" disabled={busy} onClick={() => setProposal(null)}>Descartar</Button>
            <Button type="button" className="assistant-generate" disabled={busy || selectedPaths.length === 0} onClick={applyProposal}>
              {operation === 'apply' ? <LoaderCircle size={15} className="spin" /> : <Check size={15} />}
              Aplicar archivos seleccionados
            </Button>
          </div>
          <p className="assistant-muted">No se cambian dependencias ni archivos de build. Compila el proyecto después de aplicar el código.</p>
        </div>
      )}

      {(apiError || authError) && (
        <div className="assistant-error" role="status">{authError || apiError}</div>
      )}
    </section>
  );
}
