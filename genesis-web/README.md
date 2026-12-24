# Genesis Engine Web Editor

A browser-based editor foundation for Genesis Engine, built with Vite, TypeScript, and Three.js.

## Run locally

```bash
cd genesis-web
npm install
npm run dev
```

Open the forwarded port 5173 in Codespaces.

## Current capabilities

- Professional dock-style editor layout: World Outliner, 3D viewport, Details inspector, Content Browser.
- Three.js viewport with orbit/pan/zoom camera, lighting, shadows, grid, and axes.
- Select objects from the viewport or hierarchy.
- Move, rotate, and scale selected objects with transform gizmos.
- Edit transforms in the Details panel.
- Add and delete primitive placeholder objects.
- Open and save Genesis Scene Format v0.4 JSON files.
- Import GLB files into the current session's Content Browser.

## Current limitations

- The sample scene uses clearly provisional procedural placeholders; no production GLB models are bundled.
- GLB imports are listed in the Content Browser but are not yet instantiated into the scene.
- Scene validation in the browser is basic; the Rust core remains the authoritative validator.
- Play mode, physics, material authoring, and runtime integration are not implemented yet.
- Imported assets are session-local and are not copied into the repository.

This is an editor foundation, not a finished Unreal Engine replacement.
