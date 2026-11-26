/** Module rules for the visualization script: no type imports another, and no import loops. */
module.exports = {
  forbidden: [
    { name: "no-circular", severity: "error", from: {}, to: { circular: true } },
    {
      name: "types-stay-apart",
      severity: "error",
      from: { path: "^src/types/([^/]+)[.]ts$" },
      to: { path: "^src/types/", pathNot: "^src/types/$1[.]ts$" },
    },
  ],
  options: {
    doNotFollow: { path: "node_modules" },
    tsPreCompilationDeps: true,
    tsConfig: { fileName: "tsconfig.json" },
  },
};
