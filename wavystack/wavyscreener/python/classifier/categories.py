from enum import Enum


class CatalystCategory(str, Enum):
    FDA_APPROVAL = "fda_approval"
    CLINICAL_TRIAL = "clinical_trial"
    EARNINGS_BEAT = "earnings_beat"
    EARNINGS_MISS = "earnings_miss"
    GUIDANCE_RAISE = "guidance_raise"
    GUIDANCE_LOWER = "guidance_lower"
    MATERIAL_AGREEMENT = "material_agreement"
    GOVERNMENT_CONTRACT = "government_contract"
    MERGER_ACQUISITION = "merger_acquisition"
    OFFERING = "offering"
    ATM_AGREEMENT = "atm_agreement"
    REVERSE_SPLIT = "reverse_split"
    ANALYST_UPGRADE = "analyst_upgrade"
    ANALYST_DOWNGRADE = "analyst_downgrade"
    INSIDER_BUYING = "insider_buying"
    INSIDER_SELLING = "insider_selling"
    SECTOR_HYPE = "sector_hype"
    SYMPATHETIC_MOVE = "sympathetic_move"
    UNUSUAL_VOLUME = "unusual_volume"
    DELISTING_NOTICE = "delisting_notice"
    BANKRUPTCY = "bankruptcy"
    UNKNOWN = "unknown"


BULLISH_CATEGORIES = {
    CatalystCategory.FDA_APPROVAL,
    CatalystCategory.CLINICAL_TRIAL,
    CatalystCategory.EARNINGS_BEAT,
    CatalystCategory.GUIDANCE_RAISE,
    CatalystCategory.MERGER_ACQUISITION,
    CatalystCategory.GOVERNMENT_CONTRACT,
    CatalystCategory.MATERIAL_AGREEMENT,
    CatalystCategory.ANALYST_UPGRADE,
    CatalystCategory.INSIDER_BUYING,
    CatalystCategory.SECTOR_HYPE,
}

RISK_CATEGORIES = {
    CatalystCategory.OFFERING,
    CatalystCategory.ATM_AGREEMENT,
    CatalystCategory.DELISTING_NOTICE,
    CatalystCategory.BANKRUPTCY,
    CatalystCategory.EARNINGS_MISS,
    CatalystCategory.GUIDANCE_LOWER,
    CatalystCategory.INSIDER_SELLING,
}

CATEGORY_LABELS = [c.value for c in CatalystCategory]
