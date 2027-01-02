# Parts that stand in each other: what goes right through, what sank into what it stands
# on, what nobody can see, and two faces in one place. What only sinks in a little is a joint.
UP, ASIDE = Vector((0, 0, 1)), Vector((0.137, 0.071, 0.988)).normalized()
DONE = {}  # two parts that stand to each other as before are not measured again


def within(part, p):
    """Whether `p` is inside a closed part: a line out of it crosses the skin an odd number of times."""
    times, p = 0, Vector(p)
    while times < 64:
        hit = part.tree.ray_cast(p, ASIDE)
        if hit[0] is None:
            break
        times, p = times + 1, hit[0] + ASIDE * 1e-6 * max(1, part.size)
    return times % 2 == 1


def halves(points, far, wall):
    """How many big groups `points` fall into, when the skin of `wall` keeps them apart."""
    tree, head = KDTree(len(points)), list(range(len(points)))
    for i, p in enumerate(points):
        tree.insert(p, i)
    tree.balance()

    def first(i):
        while head[i] != i:
            head[i] = head[head[i]]
            i = head[i]
        return i

    for i, p in enumerate(points):
        p = Vector(p)
        for q, j, away in tree.find_range(p, far):
            if j > i and first(i) != first(j) and (wall is None or away < 1e-9 or wall.tree.ray_cast(p, q - p, away)[0] is None):
                head[first(i)] = first(j)
    return int((np.bincount([first(i) for i in range(len(points))]) > 0.04 * len(points)).sum()) if len(points) else 0


def stands_in(x, y, points, inside):
    """How deep `x` is in something flat that it stands on, or 0."""
    deep, level = 0.0, None
    for p in points[inside] if y.closed else points[(points[:, 2] >= x.low[2]) & (points[:, 2] < y.high[2])]:
        hit = y.tree.ray_cast(Vector(p), UP, x.size * 2)
        if hit[0] is not None and abs(hit[1].z) > 0.95 and hit[3] > deep:
            deep, level = hit[3], hit[0].z
    if level is None or (points[:, 2] > level).mean() < 0.2:
        return 0.0
    under = y.tree.ray_cast(Vector((*x.at.mean(0)[:2], x.high[2] + x.size)), -UP)
    if under[0] is None or abs(under[0].z - level) > 0.01 * x.size:
        return 0.0  # its middle isn't over it: a handle beside the rim of its mug
    # The crown of a head is flat where a horn grows out of it, but it is no table.
    same = (abs(y.normals[:, 2]) > 0.999) & (abs(y.at[y.tris[:, 0], 2] - level) < 0.002 * x.size)
    wide = np.diff(np.concatenate([[0], y.weight]))[same].sum() / 2
    return deep if wide > 0.15 * np.prod((y.high - y.low)[:2]) else 0.0


def cut(x, y):
    """(what is wrong, how deep) for `x` that stands in `y`."""
    points = x.spread(1200)[0]
    box = ((points >= y.low) & (points <= y.high)).all(1)
    inside = np.array([b and y.closed and within(y, p) for b, p in zip(box, points)], bool)
    if inside.mean() > 0.9 and np.mean([y.tree.find_nearest(p)[3] > 2e-4 * y.size for p in points[inside]]) > 0.97:
        return ("hidden", 0.0) if inside.mean() > 0.97 and not see_through(y.obj) else (None, 0.0)
    if not x.tree.overlap(y.tree):
        return None, 0.0
    deep = max((y.tree.find_nearest(p)[3] for p in points[inside]), default=0.0)
    if not see_through(y.obj):
        outside, far = points[~inside], 3 * math.sqrt(x.area / len(points))
        sides = halves(outside, far, y)
        if 2 <= sides <= 3 and halves(outside, far, None) < sides:
            return "pin" if kin(x, y) else "through", deep
        sunk = 0.0 if kin(x, y) else stands_in(x, y, points, inside)
        # A pole goes into its foot and a chimney into its roof: that is how they are built.
        if sunk > (0.05 if y.floor else 0.25) * (x.high[2] - x.low[2]):
            return "sunk", sunk
        # Two things on one floor. A leg in its boot is one, and has its middle in there.
        beside = abs(x.low[2] - y.low[2]) < 0.02 * x.size and not kin(x, y) and not see_through(x.obj)
        if beside and deep > 0.1 * x.size and not any(b.closed and within(b, a.at.mean(0)) for a, b in ((x, y), (y, x))):
            return "beside", deep
    return None, deep


def stuff(part, face):
    slots, mine = part.obj.material_slots, int(part.slots[face])
    return slots[mine].material if mine < len(slots) else None


def covered(p, way, far, parts):
    """Whether something lies in front of `p`, so that nobody sees it."""
    close = (q for q in parts if ((p >= q.low - far) & (p <= q.high + far)).all())
    return any(q.tree.ray_cast(Vector(p + way * far * 1e-3), Vector(way), far)[0] is not None for q in close)


def flickers(x, y, parts):
    """Whether a part of `x` lies in the same place as `y`, faces the same way and looks different."""
    points, of = x.spread(1200)
    same, one_sided = 0, x.closed and y.closed  # a sheet is seen from both sides
    for p, i in zip(points, of):
        if (p < y.low - 1e-4).any() or (p > y.high + 1e-4).any() or x.normals[i][2] < -0.95:
            continue  # nobody looks at what is under it
        hit = y.tree.find_nearest(p, 2e-4 * min(x.size, y.size))
        if hit[0] is not None:
            facing, mine = float(np.dot(hit[1], x.normals[i])), stuff(x, i)
            differs = mine is None or mine != stuff(y, hit[2])
            same += differs and (facing > 0.999 or not one_sided and facing < -0.999) and not covered(p, x.normals[i], x.size, parts)
    return same > 0.01 * len(points)


WORDS = {
    "hidden": (1, "{x} is inside {y} altogether: nobody can see it"),
    "through": (1, "{x} goes right through {y} and comes out on the other side"),
    "sunk": (2, "{x} is {deep} deep in {y}, which it should stand on"),
    "beside": (3, "{x} and {y} stand side by side and cut {deep} into each other"),
}


def cuts(parts, near, frame, found):
    """What is wrong between the parts at this frame, in `found` by its words."""
    for i, j in near:
        if late(30):
            return say("Not every pair of parts was looked at for cuts, at every frame.")
        x, y = sorted((parts[i], parts[j]), key=lambda p: p.size)
        if x.obj == y.obj:
            continue  # one mesh, of bolts and boards: real models have hundreds that cross
        if (np.minimum(x.high, y.high) - np.maximum(x.low, y.low)).min() < 0.005 * x.size:
            continue
        mark = np.concatenate([x.at[:: max(1, len(x.at) // 3)] - y.at[0], y.at[:: max(1, len(y.at) // 3)] - y.at[0]])
        old = DONE.get((x.name, y.name))
        if old is None or old[0].shape != mark.shape or abs(old[0] - mark).max() > 1e-3 * x.size:
            what, deep = cut(x, y)
            if what is None and not see_through(x.obj):
                # A bar that is longer than the pot is wide.
                other = cut(y, x)
                what, x, y = (other[0], y, x) if other[0] in ("through", "pin") else (None, x, y)
            old = DONE[(x.name, y.name)] = DONE[(y.name, x.name)] = (mark, what, deep, x, y)
        _, what, deep, x, y = old
        if what:
            line = found.setdefault((what, x.name, y.name), [0.0, []])
            line[0] = max(line[0], deep)
            line[1].append(frame)
    return None


def standing(found, done):
    """The lines about `found`: parts of one kind together, the deepest first."""
    groups, pins = {}, [f"{x} through {y}" for what, x, y in found if what == "pin"]
    if pins:
        say(f"Of one thing, and right through each other, as a pin is: {', '.join(pins[:3])}{f' and {len(pins) - 3} more' if len(pins) > 3 else ''}.")
    for (what, x, y), line in found.items():
        if what == "pin":
            continue
        groups.setdefault((what, plain_name(x), plain_name(y)), []).append((x, y, line))
    for (what, *_), of in groups.items():
        much, frames = max(line[0] for *_, line in of), {f for *_, line in of for f in line[1]}
        x, y = (together({one[i]: 0 for one in of})[0][0] for i in (0, 1))
        if what != "hidden" or len(frames) == len(done):
            when = f", at frames {over(frames)}" if len(frames) < len(done) else ""
            fault(WORDS[what][0], WORDS[what][1].format(x=x, y=y, deep=long(much)) + when)
