# What touches what at one frame, and what hangs in the air.
NEAR = 0.01  # closer than this share of its own size, a part touches
ALMOST = 0.1  # closer than this, somebody meant it to touch


def long(metres):
    metres = abs(metres)
    if metres < 0.01:
        return f"{metres * 1000:.1f} mm"
    return f"{metres * 100:.1f} cm" if metres < 1 else f"{metres:.1f} m"


def over(frames):
    """[3, 4, 5, 9] is `3-5, 9`."""
    runs = []
    for f in sorted(frames):
        if runs and f == runs[-1][1] + 1:
            runs[-1][1] = f
        else:
            runs.append([f, f])
    return ", ".join(f"{a}" if a == b else f"{a}-{b}" for a, b in runs[:8]) + (" and more" if len(runs) > 8 else "")


def between(a, b):
    """How far their boxes are apart."""
    return float(np.linalg.norm(np.maximum(0, np.maximum(a.low - b.high, b.low - a.high))))


def gap(a, b, reach, many=3000):
    """How far their surfaces are apart, or `reach` when it is more than that."""
    if between(a, b) >= reach:
        return reach
    if between(a, b) == 0 and a.tree.overlap(b.tree):
        return 0.0
    for x, y in ((a, b), (b, a)):
        off = np.linalg.norm(np.maximum(0, np.maximum(y.low - x.points, x.points - y.high)), axis=1)
        order = np.argsort(off, kind="stable")[:many]
        for i in order:
            if off[i] >= reach:
                break
            hit = y.tree.find_nearest(x.points[i], reach)
            if hit[0] is not None:
                reach = hit[3]
            if reach < 1e-6:
                return 0.0
    return reach


def touch(a, b):
    # Half a millimetre is no gap to the eye, unless the other part is as small as a ring.
    enough = max(NEAR * min(a.size, b.size), min(0.0005, 0.002 * max(a.size, b.size)))
    return gap(a, b, enough) < enough


def pairs(parts):
    """The ones whose boxes come near enough, the surest first."""
    lows, highs = np.array([p.low for p in parts]), np.array([p.high for p in parts])
    reach = NEAR * np.array([p.size for p in parts])[:, None]
    found = []
    for i, part in enumerate(parts):
        off = np.linalg.norm(np.maximum(0, np.maximum(lows[i + 1:] - part.high, part.low - highs[i + 1:])), axis=1)
        found += [(off[j], i, i + 1 + int(j)) for j in np.flatnonzero(off <= reach[i + 1:, 0])]
    return [(i, j) for _, i, j in sorted(found)]


def top(obj):
    """What it belongs to in the end: its parents, or the rig that bends it."""
    while up := obj.parent or next((m.object for m in obj.modifiers if m.type == "ARMATURE"), None):
        obj = up
    return obj


def kin(a, b):
    """Parts of one thing: one mesh, or under one parent."""
    return a.obj == b.obj or top(a.obj) == top(b.obj)


def joined(parts, near):
    """The number of the group that each part is in."""
    head = list(range(len(parts)))

    def first(i):
        while head[i] != i:
            head[i] = head[head[i]]
            i = head[i]
        return i

    for i, j in near:
        a, b = first(i), first(j)
        if a != b and touch(parts[i], parts[j]):
            head[a] = b
    return [first(i) for i in range(len(parts))]


def nearest(group, parts, boxes, other):
    """How near the nearest of the parts that are `other` comes to `group`, and its number."""
    best, (lows, highs) = (math.inf, None), boxes
    for a in sorted(group, key=lambda p: -p.size)[:8]:
        away = np.linalg.norm(np.maximum(0, np.maximum(a.low - highs, lows - a.high)), axis=1)
        for i in np.argsort(np.where(other, away, np.inf), kind="stable")[:min(4, other.sum())]:
            far = gap(a, parts[i], min(best[0], 1e9), 300)
            if far < best[0]:
                best = (far, i)
    return best


def loose(parts, near, floor):
    """The parts that don't hang together with the biggest: {name: (gap, to what, its own size)}."""
    label = np.array(joined(parts, near))
    weight = np.bincount(label, [p.area for p in parts])
    sizes = np.array([p.size for p in parts])
    boxes, found = (np.array([p.low for p in parts]), np.array([p.high for p in parts])), {}
    for number in np.unique(label):
        if number == weight.argmax():
            continue
        if late(25):
            say("Too many parts hang in the air to measure all of them.")
            break
        group = [p for p, of in zip(parts, label) if of == number]
        far, which = nearest(group, parts, boxes, label != number)
        other = parts[which]
        size = max(p.size for p in group)
        # A chair stands by itself. A claw on the floor beside its toe doesn't.
        whole = sizes[label == label[which]].max()
        belongs = any(kin(p, other) for p in group) or far < ALMOST * size and size < 0.2 * whole
        low = min(p.low[2] for p in group)
        level = low - min(p.low[2] for p in parts) < NEAR * size  # a floor that nobody has built
        if not belongs and (level or any(touch(p, f) for p in group for f in floor)):
            continue
        for part in sorted(group, key=lambda p: -p.size):
            found[part.name] = (far, other.name, size)
    return found


def hovers(parts, floor):
    """How far the whole model stands above its floor."""
    low = sorted(parts, key=lambda p: p.low[2])[:12]
    far, under = min(((gap(p, f, 1e9, 300), f.name) for p in low for f in floor), default=(0.0, None))
    box = np.max([p.high for p in parts], 0) - np.min([p.low for p in parts], 0)
    return far, under, math.sqrt(np.prod(sorted(box)[1:]))


def plain_name(name):
    return re.sub(r"[\s._·•-]*\d+$", "", re.sub(r" \(piece \d+ [^)]*\)$", "", name))


def together(names):
    """`Cinder 1` to `Cinder 72` are one line."""
    groups = {}
    for name in names:
        groups.setdefault(plain_name(name), []).append(name)
    return [(f"{plain} ({len(of)} pieces)" if len(of) > 1 else of[0], of) for plain, of in groups.items()]


def hanging(seen, done):
    """What came off, what never touches, and a gap that somebody has to close."""
    off, never, groups = [], [], {}
    for name, how in seen.items():
        groups.setdefault(tuple(how.items()), []).append(name)
    heads = {of[0]: f"{of[0]} and {len(of) - 1} more on it" if len(of) > 1 else of[0] for of in groups.values()}
    for title, of in together(heads):
        title = heads.get(title, title)
        frames = {f for name in of for f in seen[name]}
        gaps = [seen[name][f] for name in of for f in seen[name]]
        low, high = min(g[0] for g in gaps), max(g[0] for g in gaps)
        other, size = min(gaps)[1:]
        if len(frames) < len(done):
            off.append((high, f"{title}: away from the rest at frames {over(frames)}, up to {long(high)} from {other}"))
        elif low < ALMOST * size and high - low < NEAR * size:
            fault(4, f"{title}: {long(low)} off {other}, and touches nothing")
        else:
            never.append((high, f"{title}: {long(low)}{f' to {long(high)}' if high - low > NEAR * size else ''} from {other}, the nearest"))
    for key, lines in (("comes_off", off), ("never_touches", never)):
        if lines:
            FOUND[key] = [line for _, line in sorted(lines, reverse=True)[:10]]
            if len(lines) > 10:
                FOUND[key].append(f"and {len(lines) - 10} more")


def above(air):
    """The whole model over its floor: with a gap under it, or flying."""
    low, under, size = min(air, default=(0.0, None, 1.0))
    high = max(air)[0] if air else 0.0
    if low < NEAR * size:
        return
    if low < ALMOST * size and high - low < NEAR * size:
        fault(4, f"nothing touches {under}: the whole model stands {long(low)} above it")
    else:
        FOUND.setdefault("never_touches", []).insert(0, f"the whole model: {long(low)} or more above {under}")
