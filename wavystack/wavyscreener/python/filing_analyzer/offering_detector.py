import re

OFFERING_PATTERNS = [
    re.compile(r"registered\s+direct\s+offering", re.I),
    re.compile(r"public\s+offering", re.I),
    re.compile(r"secondary\s+offering", re.I),
    re.compile(r"at[\-\s]+the[\-\s]+market\s+(offering|agreement|program)", re.I),
    re.compile(r"shelf\s+registration", re.I),
    re.compile(r"equity\s+distribution\s+agreement", re.I),
    re.compile(r"securities\s+purchase\s+agreement", re.I),
    re.compile(r"placement\s+agent", re.I),
    re.compile(r"shares?\s+of\s+common\s+stock.*offering", re.I),
    re.compile(r"prospectus\s+supplement", re.I),
]

DILUTION_PATTERNS = [
    re.compile(r"warrant[s]?\s+(exercise|conversion)", re.I),
    re.compile(r"convertible\s+(note|debt|debenture)", re.I),
    re.compile(r"anti[\-\s]*dilution", re.I),
    re.compile(r"additional\s+shares\s+(authorized|issu)", re.I),
    re.compile(r"stock\s+compensation\s+plan", re.I),
    re.compile(r"cashless\s+exercise", re.I),
]

REVERSE_SPLIT_PATTERNS = [
    re.compile(r"reverse\s+stock\s+split", re.I),
    re.compile(r"reverse\s+split", re.I),
    re.compile(r"1[\-\s]*for[\-\s]*\d+\s+reverse", re.I),
    re.compile(r"share\s+consolidation", re.I),
]

MATERIAL_AGREEMENT_PATTERNS = [
    re.compile(r"definitive\s+(agreement|merger)", re.I),
    re.compile(r"material\s+agreement", re.I),
    re.compile(r"license\s+agreement", re.I),
    re.compile(r"collaboration\s+agreement", re.I),
    re.compile(r"strategic\s+(alliance|partnership|agreement)", re.I),
    re.compile(r"supply\s+agreement", re.I),
    re.compile(r"distribution\s+agreement", re.I),
]

MERGER_PATTERNS = [
    re.compile(r"merger\s+agreement", re.I),
    re.compile(r"acquisition\s+(agreement|of)", re.I),
    re.compile(r"tender\s+offer", re.I),
    re.compile(r"buyout", re.I),
    re.compile(r"business\s+combination", re.I),
    re.compile(r"plan\s+of\s+merger", re.I),
]


def detect_offering(text: str) -> dict:
    offering_matches = [p.pattern for p in OFFERING_PATTERNS if p.search(text)]
    dilution_matches = [p.pattern for p in DILUTION_PATTERNS if p.search(text)]
    reverse_split_matches = [p.pattern for p in REVERSE_SPLIT_PATTERNS if p.search(text)]
    material_matches = [p.pattern for p in MATERIAL_AGREEMENT_PATTERNS if p.search(text)]
    merger_matches = [p.pattern for p in MERGER_PATTERNS if p.search(text)]

    risk_flags = []
    if offering_matches:
        risk_flags.append("offering_detected")
    if dilution_matches:
        risk_flags.append("dilution_risk")
    if reverse_split_matches:
        risk_flags.append("reverse_split")

    return {
        "has_offering": bool(offering_matches),
        "has_dilution_risk": bool(dilution_matches),
        "has_reverse_split": bool(reverse_split_matches),
        "has_material_agreement": bool(material_matches),
        "has_merger": bool(merger_matches),
        "risk_flags": risk_flags,
        "offering_patterns": offering_matches,
        "dilution_patterns": dilution_matches,
    }
