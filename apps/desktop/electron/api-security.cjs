const allowedExtensions = ['.java', '.yml', '.yaml', '.properties', '.json', '.txt'];

function normalizeApiBaseUrl(value) {
  if (typeof value !== 'string' || value.trim().length === 0 || value.length > 2048) {
    throw new Error('Introduce la dirección de la API de VibeMC.');
  }
  let url;
  try {
    url = new URL(value.trim());
  } catch {
    throw new Error('La dirección de la API no es una URL válida.');
  }
  const loopbackHosts = new Set(['localhost', '127.0.0.1', '[::1]']);
  const isLoopback = loopbackHosts.has(url.hostname);
  if (
    (url.protocol !== 'https:' && !(url.protocol === 'http:' && isLoopback))
    || url.username
    || url.password
    || url.search
    || url.hash
  ) {
    throw new Error('La API debe usar HTTPS; HTTP solo está permitido para localhost.');
  }
  if (url.protocol === 'https:' && isLoopback && url.port === '8080') {
    url.protocol = 'http:';
  }
  return url.toString().replace(/\/+$/, '');
}

function formatApiConnectionError(apiBaseUrl, error) {
  const url = new URL(apiBaseUrl);
  const isLoopback = new Set(['localhost', '127.0.0.1', '[::1]']).has(url.hostname);
  const timedOut = error?.name === 'TimeoutError' || error?.name === 'AbortError';
  const failure = timedOut
    ? `La conexión con la API de VibeMC en ${url.origin} agotó el tiempo de espera.`
    : `No se pudo conectar con la API de VibeMC en ${url.origin}.`;
  const recovery = isLoopback
    ? 'La API local usa HTTP: configura http://127.0.0.1:8080 y confirma que VibeMC y PostgreSQL estén activos.'
    : 'Comprueba tu conexión y que la URL de la API esté disponible.';
  return `${failure} ${recovery}`;
}

function isAllowedAssistantPath(filePath) {
  if (
    typeof filePath !== 'string'
    || filePath.length === 0
    || filePath.length > 240
    || filePath.includes('\\')
    || filePath.startsWith('/')
    || filePath.split('/').some((part) => part.length === 0 || part === '.' || part === '..')
  ) {
    return false;
  }
  const sourceTree = filePath.startsWith('src/main/java/')
    || filePath.startsWith('src/main/resources/')
    || filePath.startsWith('modules/api/src/main/java/')
    || filePath.startsWith('modules/plugin/src/main/java/')
    || filePath.startsWith('modules/plugin/src/main/resources/');
  return sourceTree && allowedExtensions.some((extension) => filePath.endsWith(extension));
}

function validateAssistantEdits(edits) {
  if (!Array.isArray(edits) || edits.length === 0 || edits.length > 8) {
    throw new Error('La propuesta debe incluir entre 1 y 8 archivos.');
  }
  const paths = new Set();
  let totalBytes = 0;
  for (const edit of edits) {
    if (
      !edit
      || !isAllowedAssistantPath(edit.path)
      || paths.has(edit.path)
      || typeof edit.content !== 'string'
      || edit.content.length === 0
      || Buffer.byteLength(edit.content, 'utf8') > 24 * 1024
      || (edit.baseContent !== null && typeof edit.baseContent !== 'string')
    ) {
      throw new Error('La propuesta incluye un archivo repetido o fuera de los límites permitidos.');
    }
    totalBytes += Buffer.byteLength(edit.content, 'utf8');
    paths.add(edit.path);
  }
  if (totalBytes > 128 * 1024) {
    throw new Error('La propuesta supera el límite total de 128 KiB.');
  }
  return edits;
}

module.exports = {
  formatApiConnectionError,
  isAllowedAssistantPath,
  normalizeApiBaseUrl,
  validateAssistantEdits,
};
