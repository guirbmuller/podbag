use serde_json::Value;

fn render(info: &Value, mut template: &str) -> Result<String, String> {
    let mut output = String::new();
    while let Some((literal, rest)) = template.split_once("{{") {
        output.push_str(literal);
        let (action, tail) = rest.split_once("}}").ok_or("unclosed template action")?;
        let path = action
            .trim()
            .strip_prefix('.')
            .ok_or("expected a field such as .ServerVersion")?;
        let mut value = info;
        for field in path.split('.') {
            value = value
                .get(field)
                .ok_or_else(|| format!("unknown info field .{path}"))?;
        }
        match value {
            Value::String(text) => output.push_str(text),
            _ => output.push_str(&value.to_string()),
        }
        template = tail;
    }
    output.push_str(template);
    Ok(output)
}

pub fn run(json: bool, format: Option<&str>) -> i32 {
    let info = match podbag::paths::dirs().and_then(|dirs| podbag::api::system::engine_info(&dirs))
    {
        Ok(info) => info,
        Err(e) => return crate::image::report(&e),
    };
    if let Some(template) = format {
        match render(&info, template) {
            Ok(text) => println!("{text}"),
            Err(error) => {
                eprintln!("podbag info: {error}");
                return 1;
            }
        }
        return 0;
    }
    if json {
        println!("{info}");
        return 0;
    }

    for (label, value) in [
        ("Server Version", &info["ServerVersion"]),
        ("Containers", &info["Containers"]),
        ("  Running", &info["ContainersRunning"]),
        ("  Paused", &info["ContainersPaused"]),
        ("  Stopped", &info["ContainersStopped"]),
        ("Images", &info["Images"]),
        ("Storage Driver", &info["Driver"]),
        ("Data Directory", &info["DockerRootDir"]),
        ("Operating System", &info["OperatingSystem"]),
        ("Kernel Version", &info["KernelVersion"]),
        ("Architecture", &info["Architecture"]),
        ("CPUs", &info["NCPU"]),
        ("Swarm", &info["Swarm"]["LocalNodeState"]),
    ] {
        match value {
            Value::String(s) => println!("{label}: {s}"),
            _ => println!("{label}: {value}"),
        }
    }
    if let Some(bytes) = info["MemTotal"].as_u64() {
        println!("Total Memory: {}", podbag::stats::binary_size(bytes));
    }
    0
}
