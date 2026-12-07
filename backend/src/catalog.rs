use serde::Serialize;

/// Static catalogue of the networks and assets the app offers when creating a
/// deposit wallet. `icon` is a stable slug the mobile client maps to an
/// embedded SVG, so the UI never depends on remote images.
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
    NetworkInfo { id: "tron", name: "Tron", icon: "trx", native_symbol: "TRX", native_name: "TRON", address_hint: "T" },
    NetworkInfo { id: "solana", name: "Solana", icon: "sol", native_symbol: "SOL", native_name: "Solana", address_hint: "Base58" },
    NetworkInfo { id: "bitcoin", name: "Bitcoin", icon: "btc", native_symbol: "BTC", native_name: "Bitcoin", address_hint: "bc1" },
    NetworkInfo { id: "arbitrum", name: "Arbitrum One", icon: "arb", native_symbol: "ETH", native_name: "Ether", address_hint: "0x" },
    NetworkInfo { id: "optimism", name: "Optimism", icon: "op", native_symbol: "ETH", native_name: "Ether", address_hint: "0x" },
    NetworkInfo { id: "base", name: "Base", icon: "base", native_symbol: "ETH", native_name: "Ether", address_hint: "0x" },
    NetworkInfo { id: "avalanche", name: "Avalanche C-Chain", icon: "avax", native_symbol: "AVAX", native_name: "Avalanche", address_hint: "0x" },
    NetworkInfo { id: "litecoin", name: "Litecoin", icon: "ltc", native_symbol: "LTC", native_name: "Litecoin", address_hint: "ltc1" },
    NetworkInfo { id: "dogecoin", name: "Dogecoin", icon: "doge", native_symbol: "DOGE", native_name: "Dogecoin", address_hint: "D" },
    NetworkInfo { id: "xrp", name: "XRP Ledger", icon: "xrp", native_symbol: "XRP", native_name: "XRP", address_hint: "r" },
    NetworkInfo { id: "stellar", name: "Stellar", icon: "xlm", native_symbol: "XLM", native_name: "Stellar", address_hint: "G" },
];

pub const ASSETS: &[AssetInfo] = &[
    AssetInfo { symbol: "USDT", name: "Tether USD", icon: "usdt", token_standard: "ERC20", network: "ethereum" },
    AssetInfo { symbol: "USDT", name: "Tether USD", icon: "usdt", token_standard: "TRC20", network: "tron" },
    AssetInfo { symbol: "USDT", name: "Tether USD", icon: "usdt", token_standard: "BEP20", network: "bsc" },
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "ERC20", network: "ethereum" },
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "TRC20", network: "tron" },
    AssetInfo { symbol: "USDC", name: "USD Coin", icon: "usdc", token_standard: "SPL", network: "solana" },
    AssetInfo { symbol: "DAI", name: "Dai", icon: "dai", token_standard: "ERC20", network: "ethereum" },
];

pub fn network(id: &str) -> Option<&'static NetworkInfo> {
    NETWORKS.iter().find(|n| n.id == id)
}

pub fn asset_symbol_for(network: &str, asset: Option<&str>) -> String {
    match asset {
        Some(symbol) => symbol.to_ascii_uppercase(),
        None => crate::catalog::network(network)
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
        "ethereum" | "bsc" | "polygon" | "arbitrum" | "optimism" | "base" | "avalanche" => {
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
    }
}
