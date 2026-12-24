"""The two people who drive: what MakeHuman makes of them, what they wear, and how brown they are.

Shapes are targets of MakeHuman with their weight; "l-" stands for both sides."""

PEMAIN = dict(
    nama="pemain",
    mobil="mpv",
    # the late twenties, a head shorter than a European, Javanese: mostly asian, broader in nose and lips
    tubuh=dict(gender=1.0, age=0.53, muscle=0.52, weight=0.50, proportions=0.5, height=0.47, cupsize=0.5, firmness=0.5, race=dict(asian=0.68, caucasian=0.05, african=0.27)),
    bentuk={
        "nose/nose-scale-horiz-incr": 0.25,
        "nose/nose-width3-incr": 0.35,
        "nose/nose-flaring-incr": 0.25,
        "nose/nose-hump-decr": 0.15,
        "eyes/l-eye-epicanthus-in": 0.30,
        "eyes/l-eye-scale-incr": 0.10,
        "cheek/l-cheek-bones-incr": 0.30,
        "head/head-oval": 0.35,
        "chin/chin-width-decr": 0.15,
        "mouth/mouth-lowerlip-volume-incr": 0.20,
        "mouth/mouth-upperlip-volume-incr": 0.15,
        "eyebrows/eyebrows-angle-up": 0.30,
    },
    kulit=("skins/young_asian_male/young_lightskinned_male_diffuse3.png", (0.880, 0.795, 0.700)),
    rambut=("short01", (0.62, 0.56, 0.53)),
    alis="eyebrow008",
    baju="male_casualsuit06",
    sepatu="shoes02",
    kumis=0.0,
    uban=0.0,
)
SUPRI = dict(
    nama="supri",
    mobil="hatch",
    # in his forties, years in the sun, a belly and a moustache
    tubuh=dict(gender=1.0, age=0.70, muscle=0.50, weight=0.70, proportions=0.42, height=0.44, cupsize=0.5, firmness=0.5, race=dict(asian=0.66, caucasian=0.04, african=0.30)),
    bentuk={
        "nose/nose-scale-horiz-incr": 0.40,
        "nose/nose-width3-incr": 0.45,
        "nose/nose-flaring-incr": 0.30,
        "nose/nose-volume-incr": 0.25,
        "eyes/l-eye-bag-incr": 0.35,
        "eyes/l-eye-epicanthus-in": 0.25,
        "cheek/l-cheek-bones-incr": 0.35,
        "cheek/l-cheek-volume-incr": 0.25,
        "head/head-square": 0.30,
        "head/head-fat-incr": 0.20,
        "neck/neck-double-incr": 0.35,
        "stomach/stomach-pregnant-incr": 0.18,
        "mouth/mouth-lowerlip-volume-incr": 0.25,
        "mouth/mouth-laugh-lines-in": 0.30,
    },
    kulit=("skins/middleage_asian_male/middleage_lightskinned_male_diffuse2.png", (0.800, 0.690, 0.590)),
    rambut=("short04", (0.55, 0.52, 0.50)),
    alis="eyebrow010",
    baju="male_casualsuit03",
    sepatu="shoes04",
    kumis=1.0,
    # how grey he is
    uban=0.12,
)
SEMUA = dict(pemain=PEMAIN, supri=SUPRI)
