<h1 align="center">Isotropix Clarisse - Look Development and Lighting Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-7e57c2?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><i>Isotropix Clarisse - look development, lighting tool, scene assembly, VFX rendering</i></p>

<p align="center"><img src="./assets/cover.png" alt="Isotropix Clarisse on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Launch the Installer</h2>

<p align="center">
  <a href="https://apayne31.github.io/isotropix-clarisse/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Isotropix Clarisse

Isotropix Clarisse is a look development and lighting application from Isotropix, built for assembling and rendering complex 3D scenes. It uses a deferred scene description model so artists can light, shade, and render heavy production scenes from a Windows workstation without loading every polygon into memory.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core x86-64 | 16-core or higher |
| RAM | 16 GB | 64 GB or higher |
| GPU | OpenGL 4.0 capable card | Professional GPU with current drivers |
| Storage | 20 GB free for install and cache | NVMe SSD for scene and texture cache |
| Product | Standalone license, network or node-locked | Floating license server for teams |

## Recipes

### Recipe 1: Import an Alembic cache into a scene

Bring a published animation cache into Clarisse as a renderable geometry stream.

1. Open the **File** menu and choose **Import > Alembic**.
2. Pick the `.abc` file and confirm the import options dialog.
3. In the **Project** view, locate the created `GeometryBundle` and drag it into your scene.
4. Set the **Frame Range** on the bundle to match the cache start and end frames.

**Gotcha:** Alembic files with shifting topology will not update instancer assignments across frames, so bake stable topology before export.

### Recipe 2: Set up an image-based lighting environment

Add an HDRI dome so your lookdev renders pick up realistic reflections and fill.
​
1. Add a **Light** via **Create > Light > Environment**.
2. In the light attributes, set the **Texture** slot to your `.exr` HDRI.
3. Adjust **Intensity** and enable **Visible to Camera** only if you want the dome in frame.
4. Rotate the environment using its transform to place the sun direction.

**Gotcha:** Environment lights ignore shadow settings on their own, so pair the HDRI with a directional light if you need crisp cast shadows.

### Recipe 3: Build a shading layer with texture references

Create a layered material that blends a texture map over a base color.

1. Right-click in the **Shading** view and create a **Material**.
2. Add a **Texture** node, point it at your `.tx` or `.exr` map, and connect it.
3. Insert a **Layer** or **Mix** node to combine the texture with the base color.
4. Assign the material to a geometry by dragging it onto the object in the **Project** view.

**Gotcha:** Textures are cached per render session, so editing a map on disk requires a cache refresh before the change appears.

### Recipe 4: Scatter instances across a surface

Populate a ground plane with many copies of a prop using a point cloud or scatter node.

1. Select the target surface and add a **Point Cloud Generator** from the **Create** menu.
2. Set the point count and distribution radius in the generator attributes.
3. Create a **Geometry Instancer** and connect the generator and the source prop.
4. Scatter density is controlled by the generator, so tune it before final render.

**Gotcha:** Instancer transforms are evaluated at render time, so viewport preview may show fewer instances than the final frame.

### Recipe 5: Configure a render pass and output

Set up a beauty pass with AOVs and write frames to disk.

1. Open **Render Settings** and add an **Image** output with a file path and frame range.
2. Add AOVs such as **Diffuse**, **Specular**, and **Z** in the render pass.
3. Choose your renderer and set sampling and resolution.
4. Click **Render** and monitor progress in the render view.

**Gotcha:** Output paths with spaces or non-ASCII characters can break frame writing, so keep the render directory path plain.

### Recipe 6: Pack a scene for another workstation

Consolidate referenced textures and caches so the scene opens elsewhere.
​
1. Use **File > Archive** or the scene packaging command to collect dependencies.
2. Choose a destination folder for the packaged project.
3. Verify all texture and cache references moved into the archive.
4. Open the packaged scene on the target machine to confirm paths resolve.

**Gotcha:** Absolute paths in texture references are not rewritten, so inspect the archive before handing it off.

## FAQ

### How does Clarisse handle very large scenes without running out of memory?

Clarisse uses a deferred geometry evaluation model and out-of-core caches, so large scenes are streamed rather than fully resident in RAM.
​
### Can I run Clarisse renders on a farm?

Yes. Clarisse ships with command-line render and batch tools that a render manager can launch across nodes with a shared license server.

### What file formats does Clarisse read for geometry?

Alembic, OBJ, and its native formats are supported, along with point cloud and USD-style interchange depending on version.

### Does Clarisse support OSL or custom shaders?

Clarisse supports OSL shaders and its own shading node graph, letting you write procedural shaders for lookdev work.

## Notes
​
Isotropix Clarisse is a product of Isotropix. Windows is a trademark of Microsoft Corporation. All other product and company names mentioned are the property of their respective owners.

<!-- m:f56dedeb73 -->
