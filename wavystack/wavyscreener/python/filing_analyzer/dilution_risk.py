import re

PRICE_PATTERN = re.compile(r"\$\s*([\d,.]+)\s*per\s+share", re.I)
SHARES_PATTERN = re.compile(r"([\d,]+)\s+shares?\s+of\s+common\s+stock", re.I)
WARRANT_PATTERN = re.compile(r"warrant[s]?\s+to\s+purchase\s+([\d,]+)\s+shares?", re.I)
EXERCISE_PRICE_PATTERN = re.compile(r"exercise\s+price\s+of\s+\$\s*([\d,.]+)", re.I)


def parse_number(s: str) -> float:
    return float(s.replace(",", ""))


def assess_dilution(filing_text: str, current_price: float | None = None) -> dict:
    offering_price_match = PRICE_PATTERN.search(filing_text)
    shares_match = SHARES_PATTERN.search(filing_text)
    warrant_match = WARRANT_PATTERN.search(filing_text)
    exercise_match = EXERCISE_PRICE_PATTERN.search(filing_text)

    offering_price = parse_number(offering_price_match.group(1)) if offering_price_match else None
    shares_offered = parse_number(shares_match.group(1)) if shares_match else None
    warrant_shares = parse_number(warrant_match.group(1)) if warrant_match else None
    exercise_price = parse_number(exercise_match.group(1)) if exercise_match else None

    discount_pct = None
    if offering_price and current_price and current_price > 0:
        discount_pct = round(((current_price - offering_price) / current_price) * 100, 1)

    risk_level = "low"
    risk_score = 0

    if discount_pct is not None and discount_pct > 20:
        risk_level = "high"
        risk_score += 10
    elif discount_pct is not None and discount_pct > 10:
        risk_level = "medium"
        risk_score += 5

    if warrant_shares:
        risk_score += 5
        if risk_level == "low":
            risk_level = "medium"

    if shares_offered and shares_offered > 10_000_000:
        risk_score += 3

    return {
        "offering_price": offering_price,
        "shares_offered": shares_offered,
        "warrant_shares": warrant_shares,
        "exercise_price": exercise_price,
        "discount_pct": discount_pct,
        "risk_level": risk_level,
        "risk_score": min(risk_score, 15),
    }
