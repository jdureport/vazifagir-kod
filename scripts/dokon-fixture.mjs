// Microsoft Store suratlari uçun namunaviy kompyuter: hamma dastur nomi öylab topilgan, uçinçi tomon belgilari yöq.
// Usage: node scripts/dokon-fixture.mjs <out.json>
import { readFileSync, writeFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync("tools/window-probe/fixtures/desktop.json", "utf8"));
const GB = 1024 ** 3, MB = 1024 ** 2;
const base = fixture.snapshot.processes[0];
// fayl, nomi, işlab çiquvçi, xotira (MB), protsessor (%), jarayonlar soni, Windows qismi
const programs = [
  ["Rasmxona.exe", "Rasmxona", "Namuna", 4310, 5, 1],
  ["Sayohat.exe", "Sayohat brauzeri", "Namuna", 3842, 9, 6],
  ["Montaj.exe", "Montaj", "Namuna", 2368, 3, 3],
  ["Musiqa.exe", "Musiqa", "Namuna", 612, 0.4, 2],
  ["Suhbat.exe", "Suhbat", "Namuna", 840, 1, 1],
  ["Hujjatlar.exe", "Hujjatlar", "Namuna", 1286, 0.6, 1],
  ["Jadval.exe", "Jadval", "Namuna", 702, 0.3, 1],
  ["Bulut.exe", "Bulut", "Namuna", 392, 0.1, 1],
  ["argus.exe", "Vazifagir", "Jamoliddin", 96, 0.3, 1],
  ["Taqvim.exe", "Taqvim", "Namuna", 160, 0, 1],
  ["explorer.exe", "Windows Explorer", "Microsoft Corporation", 274, 1, 1, true],
  ["dwm.exe", "Desktop Window Manager", "Microsoft Corporation", 218, 1, 1, true],
  ["svchost.exe", "Host Process for Windows Services", "Microsoft Corporation", 640, 1, 1, true],
];
let pid = 1000;
fixture.snapshot.processes = programs.flatMap(([name, description, company, memory, cpu, count, windows = false]) => {
  const root = (pid += 100);
  return Array.from({ length: count }, (_, i) => ({
    ...structuredClone(base),
    pid: root + i, ppid: i ? root : 0, createTime: 1_700_000_000_000 + root + i,
    name, description, company,
    path: `C:\\Program Files\\${name}`,
    cpu: cpu / count, privateWs: Math.round((memory * MB) / count), workingSet: Math.round((memory * MB) / count),
    windowsProcess: windows, windowsCore: name === "dwm.exe", appWindow: !windows && !i, suspended: false,
    diskRead: 0, diskWrite: name === "Montaj.exe" ? 11_700_000 : 0, webView: undefined, subprocess: undefined,
  }));
});
const total = 32 * GB, available = 9 * GB;
Object.assign(fixture.snapshot.system, { memTotal: total, memAvailable: available, memUsed: total - available, cpu: 24, uptimeMs: 9e6 });
fixture.snapshot.windows = [];
fixture.settings.language = "uz-UZ";
fixture.info.version = JSON.parse(readFileSync("package.json", "utf8")).version;
// Store naşrida protsessor harorati yöq, suratda ham körinmasin.
fixture.info.kernelSensorsSupported = false;
fixture.historyChannels = fixture.historyChannels.filter(({ key }) => key !== "cpuTemp");
// nomi, Windows bilan yoqiladimi
const startup = [["Suhbat", true], ["Bulut", true], ["Musiqa", false], ["Sayohat brauzeri", false], ["Rasmxona", false], ["Taqvim", true], ["Montaj", false]];
fixture.startup = startup.map(([name, enabled]) => {
  const path = `C:\\Program Files\\${name}\\${name}.exe`;
  return {
    id: `hkcuRun|${name}`, name, entry: name, blocked: null, command: `"${path}"`, path, location: "hkcuRun",
    machine: false, enabled, exists: true, publisher: "Namuna", description: name, icon: null,
  };
});
// Qurilma nomlari ham namunaviy.
const devices = [
  ["Samsung SSD 990 PRO 2TB", "Namuna SSD 2 TB"],
  ["WDC WD40EZAZ-00SF3B0", "Namuna HDD 4 TB"],
  ["NVIDIA GeForce RTX 4060 Laptop GPU", "Namuna grafika kartasi"],
  ["Mock Core i5-13500HX", "Namuna protsessor"],
  ["Intel(R) Wi-Fi 6E AX211 160MHz", "Namuna Wi-Fi adapteri"],
];
let text = JSON.stringify(fixture);
for (const [real, sample] of devices) text = text.replaceAll(real, sample);
writeFileSync(process.argv[2], text);
