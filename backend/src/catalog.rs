use serde::Serialize;

/// Static catalogue of the networks and assets the app offers when creating a
/// deposit wallet. `icon` is a stable slug the mobile client maps to an
/// embedded SVG, so the UI never depends on remote images.
///
/// The list mirrors the blockchain-sdk-php registry
/// (https://github.com/MrOkwor/blockchain-sdk-php): 19 networks, 19 native
/// assets and 43 token assets, 62 asset/network pairs in total.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct NetworkInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub native_symbol: &'static str,
    pub native_name: &'static str,
    pub address_hint: &'static str,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct AssetInfo {
    pub symbol: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub token_standard: &'static str,
    pub network: &'static str,
}

pub const NETWORKS: &[NetworkInfo] = &[
    NetworkInfo { id: "ethereum", name: "Ethereum", icon: "eth", native_symbol: "ETH", native_name: "Ether", address_hint: "0x" },
    NetworkInfo { id: "bsc", name: "BNB Smart Chain", icon: "bnb", native_symbol: "BNB", native_name: "BNB", address_hint: "0x" },
    NetworkInfo { id: "polygon", name: "Polygon", icon: "pol", native_symbol: "POL", native_name: "Polygon", address_hint: "0x" },
    NetworkInfo { id: "arbitrum", name: "Arbitrum One", icon: "arb", native_symbol: "ETH", native_name: "Ether", address_hint: "0x" },
    NetworkInfo { id: "optimism", name: "Optimism", icon: "op", native_symbol: "ETH", native_name: "Ether", address_hint: "0x" },
    NetworkInfo { id: "base", name: "Base", icon: "base", native_symbol: "ETH", native_name: "Ether", address_hint: "0x" },
    NetworkInfo { id: "avalanche", name: "Avalanche C-Chain", icon: "avax", native_symbol: "AVAX", native_name: "Avalanche", address_hint: "0x" },
    NetworkInfo { id: "fantom", name: "Fantom", icon: "ftm", native_symbol: "FTM", native_name: "Fantom", address_hint: "0x" },
    NetworkInfo { id: "cronos", name: "Cronos", icon: "cro", native_symbol: "CRO", native_name: "Cronos", address_hint: "0x" },
    NetworkInfo { id: "linea", name: "Linea", icon: "linea", native_symbol: "ETH", native_name: "Ether", address_hint: "0x" },
    NetworkInfo { id: "scroll", name: "Scroll", icon: "scroll", native_symbol: "ETH", native_name: "Ether", address_hint: "0x" },
    NetworkInfo { id: "zksync", name: "zkSync Era", icon: "zksync", native_symbol: "ETH", native_name: "Ether", address_hint: "0x" },
    NetworkInfo { id: "celo", name: "Celo", icon: "celo", native_symbol: "CELO", native_name: "Celo", address_hint: "0x" },
    NetworkInfo { id: "mantle", name: "Mantle", icon: "mnt", native_symbol: "MNT", native_name: "Mantle", address_hint: "0x" },
    NetworkInfo { id: "solana", name: "Solana", icon: "sol", native_symbol: "SOL", native_name: "Solana", address_hint: "Base58" },
    NetworkInfo { id: "tron", name: "Tron", icon: "trx", native_symbol: "TRX", native_name: "TRON", address_hint: "T" },
    NetworkInfo { id: "bitcoin", name: "Bitcoin", icon: "btc", native_symbol: "BTC", native_name: "Bitcoin", address_hint: "bc1" },
    NetworkInfo { id: "litecoin", name: "Litecoin", icon: "ltc", native_symbol: "LTC", native_name: "Litecoin", address_hint: "ltc1" },
    NetworkInfo { id: "xrp", name: "XRP Ledger", icon: "xrp", native_symbol: "XRP", native_name: "XRP", address_hint: "r" },
];

pub const ASSETS: &[AssetInfo] = &[
    // Ethereum (ERC-20)
    AssetInfo { symbol: "USDT", name: "Tether USD", icon: "usdt", token_standard: "ERC20", network: "ethereum" },
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "ERC20", network: "ethereum" },
    AssetInfo { symbol: "WBTC", name: "Wrapped Bitcoin", icon: "wbtc", token_standard: "ERC20", network: "ethereum" },
    AssetInfo { symbol: "DAI", name: "Dai", icon: "dai", token_standard: "ERC20", network: "ethereum" },
    AssetInfo { symbol: "LINK", name: "Chainlink", icon: "link", token_standard: "ERC20", network: "ethereum" },
    AssetInfo { symbol: "UNI", name: "Uniswap", icon: "uni", token_standard: "ERC20", network: "ethereum" },
    // BNB Smart Chain (BEP-20)
    AssetInfo { symbol: "USDT", name: "Tether USD", icon: "usdt", token_standard: "BEP20", network: "bsc" },
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "BEP20", network: "bsc" },
    AssetInfo { symbol: "BTCB", name: "Bitcoin BEP-20", icon: "btcb", token_standard: "BEP20", network: "bsc" },
    AssetInfo { symbol: "ETH", name: "Ether (BEP-20)", icon: "eth", token_standard: "BEP20", network: "bsc" },
    AssetInfo { symbol: "CAKE", name: "PancakeSwap", icon: "cake", token_standard: "BEP20", network: "bsc" },
    AssetInfo { symbol: "FDUSD", name: "First Digital USD", icon: "fdusd", token_standard: "BEP20", network: "bsc" },
    // Polygon (ERC-20)
    AssetInfo { symbol: "USDT", name: "Tether USD", icon: "usdt", token_standard: "ERC20", network: "polygon" },
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "ERC20", network: "polygon" },
    AssetInfo { symbol: "WETH", name: "Wrapped Ether", icon: "weth", token_standard: "ERC20", network: "polygon" },
    // Arbitrum One (ERC-20)
    AssetInfo { symbol: "USDT", name: "Tether USD", icon: "usdt", token_standard: "ERC20", network: "arbitrum" },
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "ERC20", network: "arbitrum" },
    AssetInfo { symbol: "ARB", name: "Arbitrum", icon: "arb", token_standard: "ERC20", network: "arbitrum" },
    // Optimism (ERC-20)
    AssetInfo { symbol: "USDT", name: "Tether USD", icon: "usdt", token_standard: "ERC20", network: "optimism" },
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "ERC20", network: "optimism" },
    AssetInfo { symbol: "OP", name: "Optimism", icon: "op", token_standard: "ERC20", network: "optimism" },
    // Base (ERC-20)
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "ERC20", network: "base" },
    AssetInfo { symbol: "USDT", name: "Tether USD", icon: "usdt", token_standard: "ERC20", network: "base" },
    AssetInfo { symbol: "CBBTC", name: "Coinbase Wrapped BTC", icon: "cbbtc", token_standard: "ERC20", network: "base" },
    AssetInfo { symbol: "AERO", name: "Aerodrome", icon: "aero", token_standard: "ERC20", network: "base" },
    // Avalanche C-Chain (ERC-20)
    AssetInfo { symbol: "USDT", name: "Tether USD", icon: "usdt", token_standard: "ERC20", network: "avalanche" },
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "ERC20", network: "avalanche" },
    // Fantom (ERC-20)
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "ERC20", network: "fantom" },
    // Cronos (ERC-20)
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "ERC20", network: "cronos" },
    // Linea (ERC-20)
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "ERC20", network: "linea" },
    // Scroll (ERC-20)
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "ERC20", network: "scroll" },
    // zkSync Era (ERC-20)
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "ERC20", network: "zksync" },
    // Celo (ERC-20)
    AssetInfo { symbol: "USDT", name: "Tether USD", icon: "usdt", token_standard: "ERC20", network: "celo" },
    AssetInfo { symbol: "CUSD", name: "Celo Dollar", icon: "cusd", token_standard: "ERC20", network: "celo" },
    // Mantle (ERC-20)
    AssetInfo { symbol: "USDT", name: "Tether USD", icon: "usdt", token_standard: "ERC20", network: "mantle" },
    // Solana (SPL)
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "SPL", network: "solana" },
    AssetInfo { symbol: "USDT", name: "Tether USD", icon: "usdt", token_standard: "SPL", network: "solana" },
    AssetInfo { symbol: "PYTH", name: "Pyth Network", icon: "pyth", token_standard: "SPL", network: "solana" },
    AssetInfo { symbol: "JUP", name: "Jupiter", icon: "jup", token_standard: "SPL", network: "solana" },
    AssetInfo { symbol: "BONK", name: "Bonk", icon: "bonk", token_standard: "SPL", network: "solana" },
    // Tron (TRC-20)
    AssetInfo { symbol: "USDT", name: "Tether USD", icon: "usdt", token_standard: "TRC20", network: "tron" },
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "TRC20", network: "tron" },
    AssetInfo { symbol: "USDD", name: "Decentralized USD", icon: "usdd", token_standard: "TRC20", network: "tron" },
];

pub fn network(id: &str) -> Option<&'static NetworkInfo> {
    NETWORKS.iter().find(|n| n.id.eq_ignore_ascii_case(id))
}

/// Finds the token entry for a network. A matching standard wins, otherwise the
/// first entry with the same symbol on that network is used.
pub fn find_asset(
    network: &str,
    symbol: &str,
    standard: Option<&str>,
) -> Option<&'static AssetInfo> {
    let candidates = || {
        ASSETS.iter().filter(move |a| {
            a.network.eq_ignore_ascii_case(network) && a.symbol.eq_ignore_ascii_case(symbol)
        })
    };
    if let Some(standard) = standard {
        if let Some(found) = candidates().find(|a| a.token_standard.eq_ignore_ascii_case(standard)) {
            return Some(found);
        }
    }
    candidates().next()
}

pub fn asset_symbol_for(network: &str, asset: Option<&str>) -> String {
    match asset {
        Some(symbol) if !symbol.trim().is_empty() => symbol.trim().to_ascii_uppercase(),
        _ => crate::catalog::network(network)
            .map(|n| n.native_symbol.to_string())
            .unwrap_or_else(|| "USDT".into()),
    }
}

/// Cheap shape check before an address is sent upstream. Real validation happens
/// on the KovaPay side; this stops obvious mistakes and wrong-network pastes.
pub fn address_looks_valid(network: &str, address: &str) -> bool {
    let address = address.trim();
    if address.len() < 20 || address.len() > 128 || address.contains(char::is_whitespace) {
        return false;
    }
    match network {
        "ethereum" | "bsc" | "polygon" | "arbitrum" | "optimism" | "base" | "avalanche"
        | "fantom" | "cronos" | "linea" | "scroll" | "zksync" | "celo" | "mantle" => {
            address.starts_with("0x") && address.len() == 42 && address[2..].chars().all(|c| c.is_ascii_hexdigit())
        }
        "tron" => address.starts_with('T') && address.len() == 34,
        "bitcoin" => {
            address.starts_with("bc1")
                || address.starts_with('1')
                || address.starts_with('3')
        }
        "litecoin" => address.starts_with("ltc1") || address.starts_with('L'),
        "dogecoin" => address.starts_with('D'),
        "xrp" => address.starts_with('r') && address.len() >= 25,
        "stellar" => address.starts_with('G') && address.len() == 56,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_wrong_network_addresses() {
        assert!(address_looks_valid("ethereum", "0x52908400098527886E0F7030069857D2E4169EE7"));
        assert!(!address_looks_valid("ethereum", "TQrY8tryqsYVnoD8JRnhUZ1u2j"));
        assert!(address_looks_valid("tron", "TQrY8tryqsYVnoD8JRnhUZ1u2j8Kj3sG7R"));
    }

    #[test]
    fn catalogue_is_consistent() {
        for asset in ASSETS {
            assert!(network(asset.network).is_some(), "{} has unknown network", asset.symbol);
        }
        // 19 networks + 43 tokens = 62 asset/network pairs, as the SDK offers.
        assert_eq!(NETWORKS.len(), 19);
        assert_eq!(ASSETS.len(), 43);
    }

    #[test]
    fn finds_token_and_native_symbols() {
        assert_eq!(find_asset("ethereum", "USDT", None).map(|a| a.token_standard), Some("ERC20"));
        assert_eq!(find_asset("tron", "USDT", None).map(|a| a.icon), Some("usdt"));
        assert!(find_asset("bitcoin", "USDT", None).is_none());
        assert_eq!(asset_symbol_for("bitcoin", None), "BTC");
    }
}
