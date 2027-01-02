# The pictures of what it should look like: each beside the model from the same side.
GRID, CROP = 64, 800
PLACES = {"head": r"head|face|skull|snout|beak", "feet": r"foot|feet|hoof|paw|shoe|boot|toe|claw"}


def grow(seed, free):
    """All of `free` that hangs together with `seed`."""
    while True:
        wide = seed.copy()
        wide[1:] |= seed[:-1]
        wide[:-1] |= seed[1:]
        wide[:, 1:] |= seed[:, :-1]
        wide[:, :-1] |= seed[:, 1:]
        wide &= free
        if (wide == seed).all():
            return wide
        seed = wide


def solid(mask):
    """Without its holes: a white spot on white paper is one, and the loop of a strap too."""
    frame = np.pad(mask, 1)
    edge = np.zeros_like(frame)
    edge[0] = True
    return ~grow(edge, ~frame)[1:-1, 1:-1]


def stands_out(raw):
    """The thing in a picture, 256 points wide. None where the background is too busy to tell it apart."""
    step = max(1, max(raw.shape[:2]) // 256)
    small = raw[::step, ::step]
    high, wide = small.shape[:2]
    edge = np.ones((high, wide), bool)
    edge[3:-3, 3:-3] = False
    if (small[..., 3] < 0.5).mean() > 0.02:
        mask = small[..., 3] > 0.5
    else:
        # A studio's background runs from light to dark: a bent surface through the edge of the picture.
        y, x = np.mgrid[-1:1:high * 1j, -1:1:wide * 1j]
        terms, colour = np.stack([np.ones_like(x), x, y, x * x, y * y, x * y], -1), small[..., :3].astype(float)
        use = edge.copy()
        for _ in range(3):
            fit = np.linalg.lstsq(terms[use], colour[use], rcond=None)[0]
            off = np.linalg.norm(colour - terms @ fit, axis=-1)
            use = edge & (off <= np.percentile(off[edge], 75))
        noise = np.percentile(off[edge], 75)
        if noise > 0.08:
            return None
        mask = off > max(0.08, 3 * noise)
        mask = solid(mask)
    best = np.zeros_like(mask)
    spots, luck = np.argwhere(mask), np.random.default_rng(1)
    for at in spots[luck.integers(0, len(spots), 12)] if len(spots) else ():
        if not best[tuple(at)]:
            seed = np.zeros_like(mask)
            seed[tuple(at)] = True
            best = max(best, grow(seed, mask), key=np.sum)
    return best if 0.01 < best.mean() < 0.9 and (best & edge).sum() < 0.4 * edge.sum() else None


def boxed(mask):
    """The outline in a square of its own size, and where that is: (left, bottom, side)."""
    rows, columns = np.flatnonzero(mask.any(1)), np.flatnonzero(mask.any(0))
    side = max(np.ptp(rows), np.ptp(columns)) + 1
    low, left = (rows[0] + rows[-1] + 1 - side) / 2, (columns[0] + columns[-1] + 1 - side) / 2
    y, x = (np.floor(start + (np.arange(GRID) + 0.5) * side / GRID).astype(int) for start in (low, left))
    fits = ((y >= 0) & (y < mask.shape[0]))[:, None] & ((x >= 0) & (x < mask.shape[1]))
    return mask[y.clip(0, mask.shape[0] - 1)][:, x.clip(0, mask.shape[1] - 1)] & fits, (left, low, side)


def overlap(a, b):
    return float((a & b).sum() / max(1, (a | b).sum()))


def way_to(round_, up):
    """Where the camera stands: `round_` degrees from the front towards +X, `up` degrees above."""
    a, b = math.radians(round_), math.radians(up)
    return Vector((math.sin(a) * math.cos(b), -math.cos(a) * math.cos(b), math.sin(b)))


class View:
    """A camera `near` to the middle of a thing (0: no perspective; 1: as near as the thing is
    big), from `way`. A photo of something taken close up has another outline than a drawing."""

    def __init__(self, box, round_, up, near):
        self.way, self.near = way_to(round_, up), near
        self.middle, self.size = (np.array(box[0]) + box[1]) / 2, math.dist(*box)
        self.turn, self.far = np.array(self.way.to_track_quat("Z", "Y").to_matrix()), self.size / (near or 0.3)

    def flat(self, points):
        """Where `points` are in the picture, in metres from its middle."""
        seen = (points - self.middle) @ self.turn
        return seen[:, :2] * (self.far / (self.far - seen[:, 2]))[:, None] if self.near else seen[:, :2]

    def aim(self, eye, at, wide):
        """Turns the camera so that it sees a square of `wide` round `at`."""
        lens = eye.data
        eye.location, eye.rotation_euler = Vector(self.middle) + self.way * self.far, self.way.to_track_quat("Z", "Y").to_euler()
        lens.type, lens.clip_start, lens.clip_end = "PERSP" if self.near else "ORTHO", self.far * 0.01, self.far * 20
        lens.ortho_scale, lens.angle = wide, 2 * math.atan(wide / 2 / self.far)
        lens.shift_x, lens.shift_y = at[0] / wide, at[1] / wide


def drawn(seen):
    low, high = seen.min(0), seen.max(0)
    at = ((seen - (low + high) / 2) / (high - low).max() * (GRID - 1) + GRID / 2).astype(int).clip(0, GRID - 1)
    grid = np.zeros((GRID + 2, GRID + 2), bool)
    grid[at[:, 1] + 1, at[:, 0] + 1] = True
    grid[1:-1, 1:-1] |= (grid[:-2, 1:-1] & grid[2:, 1:-1]) | (grid[1:-1, :-2] & grid[1:-1, 2:])
    return grid[1:-1, 1:-1]


def best_side(mask, clouds):
    """(overlap, frame, round, up, near) of the camera whose outline is nearest to the picture's.
    The front and the back of one thing have the same outline: then it's the front."""
    def score(frame, *where):
        cloud, box = clouds[frame]
        view = View(box, *where)
        return overlap(mask, drawn(view.flat(cloud))) - 0.01 * view.way.y, frame, *where

    found = max(score(f, r, u, 0.3) for f in clouds for r in range(-180, 180, 15) for u in (-10, 0, 10, 25, 45, 70))
    for step in (5, 3, 2):
        _, f, r, u, _ = found
        _, f, r, u, n = max(score(f, r, u, near) for near in (0, 0.15, 0.3, 0.45, 0.6, 0.8))
        found = max(score(f, r + i * step, u + j * step, n) for i in (-2, -1, 0, 1, 2) for j in (-1, 0, 1))
    return found


def place(name, parts, view, low, side):
    """Where the head or the feet are in the outline's square: (middle, middle, side), each 0 to 1."""
    points = [p.points for p in parts if re.search(PLACES[name], p.obj.name, re.I)]
    points += [np.array([rig.matrix_world @ end for end in (b.head, b.tail)]) for rig in SCENE.objects if rig.type == "ARMATURE"
               for b in rig.pose.bones if re.search(PLACES[name], b.name, re.I)]
    every = np.concatenate([p.points for p in parts])
    at = (view.flat(np.concatenate(points) if points else every) - low) / side
    if not points:
        at = at[at[:, 1] > np.percentile(at[:, 1], 100) - 0.25] if name == "head" else at[at[:, 1] < at[:, 1].min() + 0.2]
    return (*((at.min(0) + at.max(0)) / 2), float(np.clip(1.3 * np.ptp(at, axis=0).max(), 0.15, 0.6)))


def cropped(raw, left, low, side, wide):
    """A square out of the picture, as big as the picture of the model beside it."""
    y, x = (np.floor(start + (np.arange(wide) + 0.5) * side / wide).astype(int) for start in (low, left))
    piece = raw[y.clip(0, raw.shape[0] - 1)][:, x.clip(0, raw.shape[1] - 1)].copy()
    piece[(y < 0) | (y >= raw.shape[0])] = 0
    piece[:, (x < 0) | (x >= raw.shape[1])] = 0
    return square(piece, wide)


def against(eye, path, number, done, clouds, tiles):
    """One reference: how much of the outline is the same, and the details side by side."""
    raw, title = load(path), f"reference {number}"
    about_it, mask = {"picture": os.path.basename(path)}, stands_out(raw)
    FOUND.setdefault("references", []).append(about_it)
    if mask is None:
        tiles.append((title, square(raw)))
        about_it["no_outline"] = "Its background is too busy to measure it. Compare by eye."
        return
    outline_, (left, low, side) = boxed(mask)
    step = max(1, max(raw.shape[:2]) // 256)
    left, low, side = left * step, low * step, side * step
    tiles.append((title, cropped(raw, left - 0.03 * side, low - 0.03 * side, 1.06 * side, TILE)))
    _, frame, round_, up, near = best_side(outline_, clouds)
    SCENE.frame_set(frame)
    parts = done[frame][0]
    view = View(box_of(parts), round_, up, near)
    seen = view.flat(np.concatenate([p.points for p in parts]))
    wide, middle = np.ptp(seen, axis=0).max(), (seen.min(0) + seen.max(0)) / 2
    view.aim(eye, middle, 1.06 * wide)
    about_it["same_outline"] = f"{overlap(*(boxed(solid(m))[0] for m in (mask, shoot('outline', 256)[..., 3] > 0.5))):.0%}"
    about_it["seen_from"] = f"{abs(round_)} degrees from the front towards {'-X' if round_ < 0 else '+X'}, {up} up, frame {frame}"
    tiles.append((f"the model from the side of {title}", picture("same", f"as {title}")))
    rows = []
    for name in PLACES:
        x, y, part = place(name, parts, view, middle - wide / 2, wide)
        theirs = cropped(raw, left + (x - part / 2) * side, low + (y - part / 2) * side, part * side, CROP)
        view.aim(eye, middle + (np.array([x, y]) - 0.5) * wide, part * wide)
        rows.insert(0, np.concatenate([theirs, square(shoot("crop", CROP), CROP)], 1))
    eye.data.shift_x = eye.data.shift_y = 0
    save(np.concatenate(rows), f"details-{number}")
    about_it["details"] = f"details-{number}.jpg"


def references(eye, done, tiles):
    clouds = {}
    for frame, (parts, _) in done.items():
        whole = sum(p.area for p in parts)
        clouds[frame] = np.concatenate([p.spread(max(40, int(20_000 * p.area / whole)))[0] for p in parts]), box_of(parts)
    for number, path in enumerate(JOB.get("references") or [], 1):
        against(eye, path, number, done, clouds, tiles)
