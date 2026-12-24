"""Makes a person with MPFB, the MakeHuman add-on of Blender, and dresses them. Both the add-on's data and its asset pack are CC0."""
import os

import bpy
import numpy as np
from bl_ext.user_default.mpfb.services.humanservice import HumanService
from bl_ext.user_default.mpfb.services.targetservice import TargetService

# the unpacked "makehuman_system_assets_cc0.zip"
ASET = os.environ.get("ASET_MAKEHUMAN", "")


def gambar(nama):
    """A picture as height x width x 4, its first row at the bottom, colours as they are stored."""
    im = bpy.data.images.load(os.path.join(ASET, nama), check_existing=True)
    im.colorspace_settings.name = "Non-Color"
    im.alpha_mode = "CHANNEL_PACKED"
    w, h = im.size
    a = np.empty(w * h * 4, np.float32)
    im.pixels.foreach_get(a)
    return a.reshape(h, w, 4)


def lembutkan(o, baru, kali=12, faktor=0.5):
    """Takes the pinches out of a pose: the shape keeps what the standing one had of folds and edges, the bend itself becomes smooth."""
    if not o.data.shape_keys:
        o.shape_key_add(name="berdiri")
    k = o.shape_key_add(name="duduk")
    k.data.foreach_set("co", baru.astype(np.float32).ravel())
    k.value = 0
    bpy.context.view_layer.objects.active = o
    m = o.modifiers.new("lembut", "CORRECTIVE_SMOOTH")
    m.iterations, m.factor, m.rest_source, m.use_only_smooth = kali, faktor, "BIND", False
    with bpy.context.temp_override(object=o, active_object=o):
        bpy.ops.object.correctivesmooth_bind(modifier="lembut")
    k.value = 1


def manusia(P):
    """Body, rig and everything worn, standing: {part: object}."""
    b = HumanService.create_human(macro_detail_dict=P["tubuh"])
    for t, w in P["bentuk"].items():
        d, n = t.split("/")
        for n in [n, "r" + n[1:]] if n.startswith("l-") else [n]:
            TargetService.load_target(b, TargetService.target_full_path(n), weight=w, name=n)
    TargetService.bake_targets(b)
    rangka = HumanService.add_builtin_rig(b, "default_no_toes")
    o = dict(kulit=b, rangka=rangka)
    for bagian, berkas, jenis in (
        ("baju", f"clothes/{P['baju']}/{P['baju']}.mhclo", "Clothes"),
        ("sepatu", f"clothes/{P['sepatu']}/{P['sepatu']}.mhclo", "Clothes"),
        ("rambut", "hair/{0}/{0}.mhclo".format(P["rambut"][0]), "Hair"),
        ("mata", "eyes/high-poly/high-poly.mhclo", "Eyes"),
        ("alis", "eyebrows/{0}/{0}.mhclo".format(P["alis"]), "Eyebrows"),
        ("bulu", "eyelashes/eyelashes01/eyelashes01.mhclo", "Eyelashes"),
    ):
        o[bagian] = HumanService.add_mhclo_asset(os.path.join(ASET, berkas), b, asset_type=jenis, subdiv_levels=0, material_type="MAKESKIN")
    return o
