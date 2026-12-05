export function withActionableAdvice(message) {
  const output = String(message || 'Ocurrió un error sin información adicional.');
  if (/JAVA_HOME is not set|no ['"]?java['"]? command could be found|JAVA_HOME.*not defined/i.test(output)) {
    return `${output}\n\nQué hacer: revisa el JDK en “Entorno de compilación” o usa “Instalar / reparar herramientas”.`;
  }
  if (/gradle.*(not found|program not found|no se reconoce)|gradle.bat/i.test(output)) {
    return `${output}\n\nQué hacer: instala o repara Gradle desde “Entorno de compilación” y vuelve a compilar.`;
  }
  if (/maven|mvn\.cmd/i.test(output) && /(not found|program not found|no se reconoce)/i.test(output)) {
    return `${output}\n\nQué hacer: instala o repara Maven desde “Entorno de compilación” y vuelve a compilar.`;
  }
  if (/sin coordenada verificada|versión .*no está soportada|no existe en el registro/i.test(output)) {
    return `${output}\n\nQué hacer: elige una combinación de plataforma y versión que figure como compatible.`;
  }
  return output;
}
