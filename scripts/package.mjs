import { cp, readFile, writeFile } from "node:fs/promises";

const output = new URL("../dist/ClassQueue/", import.meta.url);
const index = new URL("index.html", output);
const html = await readFile(index, "utf8");
const start = /<script type="module" src="((?:\.\/)?nsh-start\.[\w-]+\.js)"><\/script>/;
if (!start.test(html)) throw new Error("Could not locate the nsh module entry point");

await cp(new URL("../extension/", import.meta.url), output, { recursive: true });
const manifest = new URL("manifest.json", output);
const source = JSON.parse(await readFile(manifest, "utf8"));
const cargo = await readFile(new URL("../Cargo.toml", import.meta.url), "utf8");
const version = /^version = "(\d+\.\d+\.\d+)"$/m.exec(cargo)?.[1];
if (!version) throw new Error("Expected a numeric Chrome version in Cargo.toml");
source.version = version;
await writeFile(manifest, `${JSON.stringify(source, null, 2)}\n`);
const toolbar = await readFile(new URL("./toolbar.html", import.meta.url), "utf8");
await writeFile(index, html
  .replace(/<link rel="modulepreload" [^>]*>\n/g, "")
  .replace("</head>", '<link rel="stylesheet" href="./toolbar.css"></head>')
  .replace("<body>", `<body>${toolbar}`).replace(start, (_, path) =>
  `<script id="students-bootstrap" type="module" data-start="./${path.replace(/^\.\//, "")}" src="./board.mjs"></script>`));
