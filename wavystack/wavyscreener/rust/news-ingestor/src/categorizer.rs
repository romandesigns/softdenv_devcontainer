use regex::Regex;
use std::sync::LazyLock;
use wavyscreener_common::models::CatalystCategory;

struct CategoryPattern {
    category: CatalystCategory,
    pattern: Regex,
}

static PATTERNS: LazyLock<Vec<CategoryPattern>> = LazyLock::new(|| {
    vec![
        CategoryPattern {
            category: CatalystCategory::FdaApproval,
            pattern: Regex::new(r"(?i)\b(fda\s+(approv|clear|grant|accept)|drug\s+approv|pdufa|nda\s+approv|bla\s+approv|breakthrough\s+therapy|fast\s+track\s+design|priority\s+review)").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::ClinicalTrial,
            pattern: Regex::new(r"(?i)\b(phase\s+[123]|clinical\s+trial|pivotal\s+study|primary\s+endpoint|topline\s+(data|results)|interim\s+(data|results|analysis))").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::EarningsBeat,
            pattern: Regex::new(r"(?i)\b(earnings\s+beat|beats?\s+(eps|estimates?|expectations?)|revenue\s+beat|tops?\s+(estimates?|expectations?)|strong\s+quarter|record\s+(revenue|earnings|quarter))").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::EarningsMiss,
            pattern: Regex::new(r"(?i)\b(earnings\s+miss|misses?\s+(eps|estimates?|expectations?)|revenue\s+miss|disappointing\s+(quarter|results)|below\s+(estimates?|expectations?)|wider\s+loss)").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::GuidanceRaise,
            pattern: Regex::new(r"(?i)\b(raises?\s+guidance|guidance\s+raise|upward\s+revision|increases?\s+(outlook|forecast)|raised\s+(full[\-\s]year|fy|annual)\s+(guidance|outlook))").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::GuidanceLower,
            pattern: Regex::new(r"(?i)\b(lowers?\s+guidance|guidance\s+(cut|lower|reduction)|downward\s+revision|reduces?\s+(outlook|forecast)|cuts?\s+(full[\-\s]year|fy|annual)\s+(guidance|outlook))").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::MergerAcquisition,
            pattern: Regex::new(r"(?i)\b(merger|acquisition|acquires?|buyout|takeover|tender\s+offer|definitive\s+agreement|to\s+(acquire|merge|buy)|going\s+private)").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::Offering,
            pattern: Regex::new(r"(?i)\b(public\s+offering|registered\s+direct|secondary\s+offering|shelf\s+registration|dilution|prices?\s+offering|common\s+stock\s+offering)").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::AtmAgreement,
            pattern: Regex::new(r"(?i)\b(at[\-\s]the[\-\s]market|atm\s+(offering|agreement|program|facility))").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::ReverseSplit,
            pattern: Regex::new(r"(?i)\b(reverse\s+(stock\s+)?split|share\s+consolidation)").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::AnalystUpgrade,
            pattern: Regex::new(r"(?i)\b(upgrade[ds]?|initiates?\s+.*\bbuy\b|raises?\s+price\s+target|bull\s+case|overweight)").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::AnalystDowngrade,
            pattern: Regex::new(r"(?i)\b(downgrade[ds]?|initiates?\s+.*\bsell\b|lowers?\s+price\s+target|bear\s+case|underweight)").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::GovernmentContract,
            pattern: Regex::new(r"(?i)\b(government\s+contract|federal\s+contract|dod\s+contract|military\s+contract|awarded?\s+(contract|deal)|defense\s+contract|gsa\s+contract)").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::MaterialAgreement,
            pattern: Regex::new(r"(?i)\b(material\s+agreement|strategic\s+(partnership|alliance|agreement)|licensing\s+agreement|collaboration\s+agreement|joint\s+venture|supply\s+agreement)").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::InsiderBuying,
            pattern: Regex::new(r"(?i)\b(insider\s+buy|director\s+(buy|purchase)|ceo\s+(buy|purchase)|officer\s+(buy|purchase)|form\s+4.*\bpurchase)").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::InsiderSelling,
            pattern: Regex::new(r"(?i)\b(insider\s+sell|director\s+sell|ceo\s+sell|officer\s+sell|form\s+4.*\bsale)").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::SectorHype,
            pattern: Regex::new(r"(?i)\b(artificial\s+intelligence|ai\s+(chip|model|platform|breakthrough)|quantum\s+comput|electric\s+vehicle|ev\s+(battery|charging)|cryptocurrency|bitcoin|blockchain|cannabis|marijuana|space\s+(launch|exploration))").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::DelistingNotice,
            pattern: Regex::new(r"(?i)\b(delist|non[\-\s]compliance|nasdaq\s+warning|listing\s+(deficiency|standards)|risk\s+of\s+delist)").unwrap(),
        },
        CategoryPattern {
            category: CatalystCategory::Bankruptcy,
            pattern: Regex::new(r"(?i)\b(chapter\s+(7|11)|bankruptcy|insolvency|going\s+concern|liquidat)").unwrap(),
        },
    ]
});

pub fn categorize_headline(headline: &str) -> CatalystCategory {
    for pat in PATTERNS.iter() {
        if pat.pattern.is_match(headline) {
            return pat.category;
        }
    }
    CatalystCategory::Unknown
}

static TICKER_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b([A-Z]{1,5})\b").unwrap()
});

/// Attempts to extract ticker symbols from text.
/// Simple heuristic: uppercase 1-5 letter words that look like tickers.
/// Filters out common English words.
pub fn extract_tickers(text: &str) -> Vec<String> {
    let stopwords: &[&str] = &[
        "THE", "AND", "FOR", "ARE", "BUT", "NOT", "YOU", "ALL", "CAN", "HER",
        "WAS", "ONE", "OUR", "OUT", "HAS", "HIS", "HOW", "ITS", "MAY", "NEW",
        "NOW", "OLD", "SEE", "WAY", "WHO", "DID", "GET", "HIM", "LET", "SAY",
        "SHE", "TOO", "USE", "FROM", "HAVE", "BEEN", "WILL", "WITH", "THIS",
        "THAT", "SOME", "THAN", "THEM", "THEN", "WHAT", "WHEN", "ALSO", "INTO",
        "JUST", "VERY", "OVER", "SUCH", "MORE", "MOST", "ONLY", "SAID", "EACH",
        "CEO", "CFO", "CTO", "FDA", "SEC", "IPO", "ATM", "EPS", "GDP", "ETF",
        "NYSE", "USA", "INC", "LLC", "LTD", "CORP", "NEWS", "AI",
    ];

    TICKER_RE
        .find_iter(text)
        .map(|m| m.as_str().to_string())
        .filter(|s| !stopwords.contains(&s.as_str()))
        .collect::<Vec<_>>()
}
