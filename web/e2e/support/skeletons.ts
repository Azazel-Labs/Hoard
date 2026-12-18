// 2D skeletons more than one test plays.

/**
 * A Spine skeleton: a red square (a region) over a bigger blue one (a mesh), both on the root bone, which turns a quarter
 * turn over a second at 24 frames a second.
 */
export const spineSkeleton = {
  skeleton: { hash: 'e2e', spine: '4.2.18', x: -40, y: -40, width: 80, height: 80, fps: 24 },
  bones: [{ name: 'root' }],
  slots: [
    { name: 'back', bone: 'root', attachment: 'back' },
    { name: 'body', bone: 'root', attachment: 'body' },
  ],
  skins: [
    {
      name: 'default',
      attachments: {
        back: {
          back: {
            type: 'mesh',
            uvs: [0, 1, 1, 1, 1, 0, 0, 0],
            triangles: [0, 1, 2, 0, 2, 3],
            vertices: [-40, -40, 40, -40, 40, 40, -40, 40],
            hull: 4,
            width: 80,
            height: 80,
          },
        },
        body: { body: { width: 40, height: 40 } },
      },
    },
  ],
  animations: {
    idle: { bones: { root: { rotate: [{ value: 0 }, { time: 1, value: 90 }] } } },
    still: {},
  },
}

export const spineAtlas = ['hero.png', 'size: 80,40', 'filter: Linear,Linear', 'body', '  bounds: 0,0,40,40', 'back', '  bounds: 40,0,40,40', ''].join('\n')
