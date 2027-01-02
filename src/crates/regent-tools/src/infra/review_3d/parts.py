# What the model is made of, and where each loose piece of it stands at this frame.
MANY = 400  # loose pieces of one mesh that are looked at one by one
KINDS = ("MESH", "CURVE", "SURFACE", "META", "FONT")


def nodes(obj):
    return [n for s in obj.material_slots if s.material and s.material.node_tree for n in s.material.node_tree.nodes]


def only_volume(obj):
    """Smoke and fire: to the quick view a box, and to the eye nothing with an edge."""
    ends = [n for n in nodes(obj) if n.type == "OUTPUT_MATERIAL"]
    return bool(ends) and all(n.inputs["Volume"].is_linked and not n.inputs["Surface"].is_linked for n in ends)


def see_through(obj):
    """Glass and water: what is in there can be seen, and may go in and out."""
    def clear(node):
        if node.type in ("BSDF_GLASS", "BSDF_REFRACTION", "BSDF_TRANSPARENT"):
            return True
        put = {i.name: i for i in node.inputs} if node.type == "BSDF_PRINCIPLED" else {}
        return bool(put) and (put["Alpha"].is_linked or put["Alpha"].default_value < 0.9 or put["Transmission Weight"].default_value > 0.5)

    return any(clear(n) for n in nodes(obj))


def span(objects):
    corners = np.array([o.matrix_world @ Vector(c) for o in objects for c in o.bound_box])
    return corners.min(0), corners.max(0)


def around(big, rest):
    """A sky or a bent backdrop. A head with its eyes in it is closed too, but no camera stands in it."""
    (low, high), others, eye = span([big]), span(rest), SCENE.camera
    sides = np.empty(len(big.data.loops), np.int64)
    big.data.loops.foreach_get("edge_index", sides)
    within = eye is None or all(low < np.array(eye.matrix_world.translation)) and all(high > np.array(eye.matrix_world.translation))
    wraps = (low <= others[0] + 0.01 * max(big.dimensions)).all() and (high >= others[1]).all()
    return wraps and (within or (np.bincount(sides) != 2).any())


def shown():
    """The meshes of the model, and apart from them its floor: what is rendered, without a backdrop."""
    all_ = [o for o in SCENE.objects if o.type in KINDS and not o.hide_render and o.visible_get() and not only_volume(o)]
    sizes, floor = {o.name: max(o.dimensions) for o in all_}, []
    for big in sorted(all_, key=lambda o: -sizes[o.name])[:6]:
        rest = [o for o in all_ if o is not big]
        if not rest or big.type != "MESH" or len(big.data.polygons) > 600:
            continue
        much = sizes[big.name] / (max(sizes[o.name] for o in rest) or 1)
        # A floor is flat, with nothing below it, unlike the top of a desk.
        (low, high), others = span([big]), span(rest)
        flat = min(big.dimensions) < 0.03 * sizes[big.name]
        lies = high[2] - low[2] < 0.1 * sizes[big.name]
        below = others[0][2] < low[2] - 0.3 * (others[1][2] - others[0][2])
        if much > 1.8 and flat and not (lies and below) or much > 3 and around(big, rest):
            all_.remove(big)
            floor += [big] if flat and lies else []
    return all_, floor


def islands(count, ends):
    """Which loose piece each vertex belongs to."""
    a, b, label = ends[:, 0], ends[:, 1], np.arange(count)
    for _ in range(400):
        low = np.minimum(label[a], label[b])
        new = label.copy()
        np.minimum.at(new, a, low)
        np.minimum.at(new, b, low)
        new = new[new]
        if np.array_equal(new, label):
            break
        label = new
    return label


PIECES, NAMES = {}, {}


def pieces(obj, count, tris):
    """The label of each vertex; one for all of them when there are too many pieces."""
    if PIECES.get(obj.name, (0,))[0] != count:
        # shortcut: a mesh of half a million points is one piece, until this is asked for.
        label = islands(count, np.concatenate([tris[:, :2], tris[:, 1:]])) if count < 500_000 else None
        many = None if label is None else len(np.unique(label[tris[:, 0]]))
        if many is None or many > MANY:
            why = f"{many} loose pieces, too many" if many else "too many points"
            say(f"{obj.name} has {why} to look at one by one: it counts as one piece, and nobody looked for one in it that floats.")
            label = np.zeros(count, np.int64)
        PIECES[obj.name] = (count, label)
    return PIECES[obj.name][1]


class Part:
    """One loose piece, in the world. `size` is between its length and its width: what is
    near for a door isn't near for a cable, and a cable isn't as big as it is long."""

    floor = False

    def __init__(self, obj, name, at, tris, slots):
        self.obj, self.name, self.at, self.tris, self.slots = obj, name, at, tris, slots
        self.low, self.high = at.min(0), at.max(0)
        long, wide = sorted(self.high - self.low)[:0:-1]
        self.size = max(math.sqrt(long * wide), 1e-6)
        a, b, c = (at[tris[:, i]] for i in range(3))
        cross = np.cross(b - a, c - a)
        double = np.linalg.norm(cross, axis=1)
        self.area = float(double.sum() / 2)
        self.normals = cross / np.maximum(double, 1e-12)[:, None]
        self.weight = np.cumsum(double)

    def spread(self, many):
        """Points all over its surface, and the triangle that each is on."""
        luck = np.random.default_rng(1)
        of = np.minimum(np.searchsorted(self.weight, luck.random(many) * self.weight[-1]), len(self.tris) - 1)
        u, v = luck.random((2, many, 1))
        u, v = np.where(u + v > 1, 1 - u, u), np.where(u + v > 1, 1 - v, v)
        a, b, c = (self.at[self.tris[of, i]] for i in range(3))
        return a + u * (b - a) + v * (c - a), of

    @functools.cached_property
    def points(self):
        return np.concatenate([self.at[:: max(1, len(self.at) // 1500)], self.spread(1200)[0]])

    @functools.cached_property
    def tree(self):
        return BVHTree.FromPolygons(self.at.tolist(), self.tris.tolist(), all_triangles=True)

    @functools.cached_property
    def edges(self):
        """Every edge as often as a face has it: in one direction, and in both."""
        ends = np.concatenate([self.tris[:, :2], self.tris[:, 1:], self.tris[:, ::-2]])
        way = ends[:, 0] * len(self.at) + ends[:, 1]
        return way, ends.min(1) * len(self.at) + ends.max(1)

    @functools.cached_property
    def closed(self):
        return bool((np.unique(self.edges[1], return_counts=True)[1] == 2).all())


def stand(objects):
    """All the parts as they stand at this frame."""
    depsgraph, parts = bpy.context.evaluated_depsgraph_get(), []
    for obj in objects:
        held = obj.evaluated_get(depsgraph)
        mesh = held.to_mesh()
        if mesh is None or not mesh.polygons:
            held.to_mesh_clear()
            continue
        mesh.calc_loop_triangles()
        at, tris = np.empty(len(mesh.vertices) * 3, np.float32), np.empty(len(mesh.loop_triangles) * 3, np.int64)
        slots = np.empty(len(mesh.loop_triangles), np.int64)
        mesh.vertices.foreach_get("co", at)
        mesh.loop_triangles.foreach_get("vertices", tris)
        mesh.loop_triangles.foreach_get("material_index", slots)
        held.to_mesh_clear()
        turn = np.array(held.matrix_world)
        at, tris = at.reshape(-1, 3) @ turn[:3, :3].T + turn[:3, 3], tris.reshape(-1, 3)
        label = pieces(obj, len(at), tris)[tris[:, 0]]
        order = np.argsort(label, kind="stable")
        groups = np.split(order, np.flatnonzero(np.diff(label[order])) + 1)
        for i, mine in enumerate(groups):
            used, own = np.unique(tris[mine], return_inverse=True)
            name = NAMES.get((obj.name, i, len(groups)))
            if not name:  # a number finds nothing in a mesh; the place where it stood first does
                middle = " ".join(f"{round(float(v), 2) + 0.0:.2f}" for v in at[used].mean(0))
                name = NAMES[obj.name, i, len(groups)] = obj.name if len(groups) == 1 else f"{obj.name} (piece {i + 1} at {middle})"
            parts.append(Part(obj, name, at[used], own.reshape(-1, 3), slots[mine]))
    return parts
