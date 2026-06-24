import re
from transformers import AutoTokenizer, AutoModelForSequenceClassification
import torch
import numpy as np

from .categories import CatalystCategory, CATEGORY_LABELS

# Keyword rules as first-pass classifier (fast, no GPU needed)
KEYWORD_RULES: list[tuple[re.Pattern, CatalystCategory]] = [
    (re.compile(r"\b(FDA|approved|approval|clearance|PDUFA|NDA|BLA|EUA)\b", re.I), CatalystCategory.FDA_APPROVAL),
    (re.compile(r"\b(phase\s*[1-4]|clinical\s*trial|trial\s*results?|endpoint|efficacy|placebo)\b", re.I), CatalystCategory.CLINICAL_TRIAL),
    (re.compile(r"\b(earnings\s*beat|EPS\s*beat|revenue\s*beat|tops?\s*estimates?|beats?\s*expectations?)\b", re.I), CatalystCategory.EARNINGS_BEAT),
    (re.compile(r"\b(earnings\s*miss|EPS\s*miss|revenue\s*miss|misses?\s*estimates?|below\s*expectations?)\b", re.I), CatalystCategory.EARNINGS_MISS),
    (re.compile(r"\b(raises?\s*guidance|guidance\s*raise|upward\s*revision|raises?\s*outlook)\b", re.I), CatalystCategory.GUIDANCE_RAISE),
    (re.compile(r"\b(lowers?\s*guidance|guidance\s*cut|downward\s*revision|lowers?\s*outlook)\b", re.I), CatalystCategory.GUIDANCE_LOWER),
    (re.compile(r"\b(merg(er|ing|e)|acqui(r|sition)|buyout|takeover|tender\s*offer)\b", re.I), CatalystCategory.MERGER_ACQUISITION),
    (re.compile(r"\b(offering|dilution|registered\s*direct|public\s*offering|secondary\s*offering|stock\s*sale)\b", re.I), CatalystCategory.OFFERING),
    (re.compile(r"\b(ATM\s*agreement|at[\-\s]*the[\-\s]*market|shelf\s*registration|equity\s*distribution)\b", re.I), CatalystCategory.ATM_AGREEMENT),
    (re.compile(r"\b(reverse\s*split|reverse\s*stock\s*split|r/s)\b", re.I), CatalystCategory.REVERSE_SPLIT),
    (re.compile(r"\b(upgrade[ds]?|price\s*target\s*raise|bull\s*case|outperform|overweight)\b", re.I), CatalystCategory.ANALYST_UPGRADE),
    (re.compile(r"\b(downgrade[ds]?|price\s*target\s*cut|bear\s*case|underperform|underweight)\b", re.I), CatalystCategory.ANALYST_DOWNGRADE),
    (re.compile(r"\b(government\s*contract|military\s*contract|defense\s*contract|federal\s*award|DOD|Pentagon)\b", re.I), CatalystCategory.GOVERNMENT_CONTRACT),
    (re.compile(r"\b(material\s*agreement|definitive\s*agreement|partnership|collaboration|license\s*agreement|strategic\s*alliance)\b", re.I), CatalystCategory.MATERIAL_AGREEMENT),
    (re.compile(r"\b(insider\s*buy|Form\s*4.*buy|director\s*purchas|officer\s*purchas)\b", re.I), CatalystCategory.INSIDER_BUYING),
    (re.compile(r"\b(insider\s*sel[l]|Form\s*4.*sell|director\s*sold|officer\s*sold)\b", re.I), CatalystCategory.INSIDER_SELLING),
    (re.compile(r"\b(delist|delisting|non[\-\s]*compliance|nasdaq\s*notice|NYSE\s*notice)\b", re.I), CatalystCategory.DELISTING_NOTICE),
    (re.compile(r"\b(bankrupt|chapter\s*(7|11)|insolvency|liquidat)\b", re.I), CatalystCategory.BANKRUPTCY),
    (re.compile(r"\b(artificial\s*intelligence|\bAI\b|quantum|EV\b|electric\s*vehicle|crypto|blockchain|bitcoin|defense|space)\b", re.I), CatalystCategory.SECTOR_HYPE),
]


def classify_by_keywords(headline: str) -> tuple[CatalystCategory, float]:
    for pattern, category in KEYWORD_RULES:
        if pattern.search(headline):
            return category, 0.85
    return CatalystCategory.UNKNOWN, 0.1


class FinBERTClassifier:
    def __init__(self, model_name: str = "ProsusAI/finbert"):
        self.tokenizer = AutoTokenizer.from_pretrained(model_name)
        self.model = AutoModelForSequenceClassification.from_pretrained(model_name)
        self.model.eval()
        self.sentiment_labels = ["positive", "negative", "neutral"]

    def get_sentiment(self, text: str) -> tuple[str, float]:
        inputs = self.tokenizer(text, return_tensors="pt", truncation=True, max_length=512)
        with torch.no_grad():
            outputs = self.model(**inputs)
        probs = torch.softmax(outputs.logits, dim=-1).squeeze()
        idx = probs.argmax().item()
        return self.sentiment_labels[idx], probs[idx].item()


class CatalystClassifier:
    def __init__(self):
        self._finbert: FinBERTClassifier | None = None

    @property
    def finbert(self) -> FinBERTClassifier:
        if self._finbert is None:
            self._finbert = FinBERTClassifier()
        return self._finbert

    def classify(self, headline: str) -> dict:
        category, keyword_conf = classify_by_keywords(headline)
        sentiment, sentiment_conf = self.finbert.get_sentiment(headline)

        if category == CatalystCategory.UNKNOWN and sentiment == "positive":
            category = CatalystCategory.SECTOR_HYPE
            keyword_conf = 0.4

        is_bullish = sentiment == "positive"
        if category == CatalystCategory.EARNINGS_BEAT and sentiment == "negative":
            category = CatalystCategory.EARNINGS_MISS
        elif category == CatalystCategory.EARNINGS_MISS and sentiment == "positive":
            category = CatalystCategory.EARNINGS_BEAT

        final_confidence = (keyword_conf * 0.6) + (sentiment_conf * 0.4)

        return {
            "category": category.value,
            "confidence": round(final_confidence, 3),
            "sentiment": sentiment,
            "sentiment_score": round(sentiment_conf, 3),
            "is_bullish": is_bullish,
        }
