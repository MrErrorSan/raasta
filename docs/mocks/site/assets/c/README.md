# Pictures for site mock C, "The name on the truck"

Everything here is made from code in `src/`: a small path tracer in a WebGL2 shader, a model built from triangles, and
the truck's paint drawn on a canvas. No downloaded models or textures. Photographs of Pakistani trucks were
looked at for reference only.

You need Node, Chrome and a graphics card. Nothing to install. Set `CHROME` if Chrome isn't in the usual place.

    node src/layers.mjs          every layer, about 6 minutes on an RTX 3060 at quality 1.3; also writes layers.json
    node src/layers.mjs 0.1      the same, quick and grainy
    node src/layers.mjs 1.3 arm,hero  only the layers with these words in their names
    node src/page.mjs            fills src/page.template.html and writes ../../c.html
    node src/stills.mjs          photographs each step from c.html, for no JavaScript and reduced motion

Edit `src/page.template.html`, not `c.html`. Run all three in this order after a change to the model.

| File | What it is |
|---|---|
| `src/tracer.js` | camera, sun, sky, materials, shadow-only ground |
| `src/mesh.js` | rounded boxes, turned shapes, tubes, cut-out letters |
| `src/paint.js` | flowers, birds, landscapes, reflective tape, signs |
| `src/scene.js` | the truck, booth, barrier, and the three models under "Will it work?", in metres |
| `src/render.mjs` | drives headless Chrome; `node src/render.mjs '<job>' out.png` for a single test picture |

Every layer comes from one parallel camera, so the truck can slide along the road by a plain shift, and `layers.json`
says where the world's origin falls in each picture. The road is an SVG drawn with the same camera.

`src/mid.json` holds where the middle and top of the three finished models are, in metres, for placing them on the page.
`hero`, `back`, `yes`, `closed` and `wrongway` are whole pictures with cameras of their own. The story's wheels turn:
`disc.webp` is laid into the wheel's plane and `wheels.webp` holds the rims and caps in front of it.

The page's story is a function of the scroll position (`draw(t)`, t from 0 to 6). `c.html#still=3.5` shows one moment.

## Paintings in the browser window

`elephant`, `rooster`, `parrot`, `horse`, `vase` and `ram` (`.webp`): The Cleveland Museum of Art, Open Access, CC0. Made smaller.

| File | Work | Source |
|---|---|---|
| elephant.webp | Royal Elephant Ramkali with a Mahout | https://clevelandart.org/art/2005.202 |
| rooster.webp | Rooster | https://clevelandart.org/art/1944.501 |
| parrot.webp | Green Parrot | https://clevelandart.org/art/1972.285 |
| horse.webp | Prince Mathu Singh of Jatoli on a Blue Horse Riding to Udaipur | https://clevelandart.org/art/2018.164 |
| vase.webp | Vase with flower arrangement and scrollwork | https://clevelandart.org/art/2013.354 |
| ram.webp | A royal ram with a gold chain | https://clevelandart.org/art/2013.298 |
