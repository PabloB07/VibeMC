use serde_json::json;
use vibemc_template::*;

fn pack() -> TemplatePack {
    pack_from_json(
        r#"{
      "id": "test-pack",
      "version": "1.0.0",
      "description": "pack de prueba",
      "files": [
        { "path": "src/main/{{package_path}}/Main.java", "content": "package {{package}};\nclass Main { /* {{name}} */ }" },
        { "path": "src/main/resources/config.yml", "content": "version: {{version}}" },
        { "path": "src/main/java/{{package_path}}/Cmd.java", "content": "// comandos", "condition": "components.command_system" },
        { "path": "src/main/java/{{package_path}}/Msg.java", "content": "// mensajes", "condition": "components.message_manager || libraries.minimessage" },
        { "path": "src/main/java/{{package_path}}/Db.java", "content": "// db", "condition": "database.driver == \"sqlite\"" },
        { "path": "scripts/build.sh", "content": "./gradlew build", "executable": true, "condition": "build_system_gradle" },
        { "path": "UNREACHABLE.txt", "content": "nunca", "condition": "components.nonexistent" }
      ]
    }"#,
    )
    .unwrap()
}

fn ctx() -> serde_json::Value {
    json!({
      "name": "Test",
      "version": "1.0.0",
      "package": "dev.vibemc.test",
      "package_path": "dev/vibemc/test",
      "components": { "command_system": true, "message_manager": false },
      "libraries": ["adventure"],
      "database": { "driver": "sqlite" },
      "build_system_gradle": true
    })
}

#[test]
fn renders_and_filters_files() {
    let files = apply_pack(&pack(), &ctx()).unwrap();
    let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
    assert!(paths.contains(&"src/main/dev/vibemc/test/Main.java"));
    assert!(paths.contains(&"src/main/resources/config.yml"));
    assert!(
        paths.contains(&"src/main/java/dev/vibemc/test/Cmd.java"),
        "command_system=true"
    );
    assert!(
        !paths.contains(&"src/main/java/dev/vibemc/test/Msg.java"),
        "message_manager=false y minimessage ausente: no debe generarse"
    );
    assert!(
        paths.contains(&"src/main/java/dev/vibemc/test/Db.java"),
        "sqlite coincide"
    );
    assert!(paths.contains(&"scripts/build.sh"));
    assert!(
        !paths.contains(&"UNREACHABLE.txt"),
        "ruta inexistente = false"
    );
}

#[test]
fn minimessage_condition_enables_message_manager() {
    let mut ctx = ctx();
    ctx["libraries"] = json!(["adventure", "minimessage"]);
    let files = apply_pack(&pack(), &ctx).unwrap();
    assert!(
        files.iter().any(|f| f.path.ends_with("Msg.java")),
        "libraries.minimessage debe activar el archivo de mensajes"
    );
}

#[test]
fn handlebars_expands_variables_in_content() {
    let files = apply_pack(&pack(), &ctx()).unwrap();
    let main = files
        .iter()
        .find(|f| f.path.ends_with("Main.java"))
        .expect("Main.java");
    assert_eq!(
        main.content,
        "package dev.vibemc.test;\nclass Main { /* Test */ }"
    );
    let cfg = files
        .iter()
        .find(|f| f.path.ends_with("config.yml"))
        .unwrap();
    assert_eq!(cfg.content, "version: 1.0.0");
}

#[test]
fn executable_flag_is_preserved() {
    let files = apply_pack(&pack(), &ctx()).unwrap();
    assert!(
        files
            .iter()
            .find(|f| f.path.ends_with("build.sh"))
            .unwrap()
            .executable
    );
    assert!(
        !files
            .iter()
            .find(|f| f.path.ends_with("Main.java"))
            .unwrap()
            .executable
    );
}

#[test]
fn maven_pack_does_not_include_gradlew() {
    let files = apply_pack(
        &pack(),
        &json!({ "package_path": "p", "build_system_gradle": false }),
    )
    .unwrap();
    assert!(!files.iter().any(|f| f.path.ends_with("build.sh")));
}

#[test]
fn condition_syntax_errors_are_reported() {
    let pack = TemplatePack {
        id: "bad".into(),
        version: "1".into(),
        description: String::new(),
        files: vec![TemplateFile {
            path: "x.txt".into(),
            content: "x".into(),
            condition: "components.command_system ==".into(),
            executable: false,
        }],
    };
    let err = apply_pack(&pack, &ctx()).unwrap_err().to_string();
    assert!(err.contains("condición inválida"), "error: {err}");
}

#[test]
fn empty_pack_is_an_error() {
    let pack = TemplatePack {
        id: "empty".into(),
        version: "1".into(),
        description: String::new(),
        files: vec![],
    };
    assert!(apply_pack(&pack, &ctx()).is_err());
}

#[test]
fn condition_evaluator_behaviour() {
    let ctx = json!({
      "components": { "a": true, "b": false },
      "libraries": ["adventure", "hikaricp"],
      "count": 3,
      "name": "plugin"
    });
    assert!(eval("components.a", &ctx).unwrap());
    assert!(!eval("components.b", &ctx).unwrap());
    assert!(
        !eval("components.missing", &ctx).unwrap(),
        "ruta inexistente = false"
    );
    assert!(eval("!components.b", &ctx).unwrap());
    assert!(eval("components.a && libraries.adventure", &ctx).unwrap());
    assert!(eval("components.b || components.a", &ctx).unwrap());
    assert!(!eval("components.b && libraries.protocollib", &ctx).unwrap());
    assert!(
        eval("libraries.hikaricp", &ctx).unwrap(),
        "pertenencia a array"
    );
    assert!(!eval("libraries.vault", &ctx).unwrap());
    assert!(eval("count == 3", &ctx).unwrap());
    assert!(eval("count != 4", &ctx).unwrap());
    assert!(eval("name == \"plugin\"", &ctx).unwrap());
    assert!(eval("name != \"otro\"", &ctx).unwrap());
    assert!(!eval("name != \"plugin\"", &ctx).unwrap());
    assert!(eval("(components.a || components.b) && !components.b", &ctx).unwrap());
    assert!(eval("!(components.b && components.a)", &ctx).unwrap());
    assert!(eval("name", &ctx).unwrap(), "truthy: string no vacío");
    assert!(!eval("components.missing.deep", &ctx).unwrap());
}

#[test]
fn string_literals_are_not_resolved() {
    let ctx = json!({ "x": true, "name": "plugin" });
    assert!(
        eval("\"components.a\"", &json!({})).unwrap(),
        "string literal = truthy"
    );
    assert!(eval("\"literal\" == \"literal\"", &ctx).unwrap());
    assert!(eval("\"literal\" != \"otra\"", &ctx).unwrap());
    assert!(!eval("\"components.a\" == \"name\"", &ctx).unwrap());
}

#[test]
fn condition_syntax_errors() {
    let ctx = json!({ "x": true });
    for bad in ["x &&", "x == ", "((x", "@bad", "x == \"sin-cerrar"] {
        assert!(eval(bad, &ctx).is_err(), "debe fallar sintaxis: {bad}");
    }
}
