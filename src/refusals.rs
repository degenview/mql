//! Built-in names refused by the indicator engine's sandbox.
//!
//! The checker reports these with their own `MQL700x` diagnostic instead of an undeclared identifier.
//! They are compile-time refusals: calling one is an error even inside a branch that never runs.

use crate::diagnostic::Code;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    File,
    Network,
    Blocking,
    Trading,
}

impl Refusal {
    pub fn code(self) -> Code {
        match self {
            Self::File => Code::FileRefused,
            Self::Network => Code::NetworkRefused,
            Self::Blocking => Code::BlockingRefused,
            Self::Trading => Code::TradingRefused,
        }
    }

    pub fn message(self, name: &str) -> String {
        let reason = match self {
            Self::File => "file access is not available to scripts",
            Self::Network => "network and messaging access is not available to scripts",
            Self::Blocking => "blocking and system UI calls are not available to scripts",
            Self::Trading => "trading and account functions are not supported in indicators",
        };
        format!("built-in '{name}' is refused: {reason}")
    }
}

const FILE_FUNCTIONS: &[&str] = &[
    "FileOpen",
    "FileOpenHistory",
    "FileClose",
    "FileIsEnding",
    "FileIsLineEnding",
    "FileReadString",
    "FileReadInteger",
    "FileReadDouble",
    "FileReadFloat",
    "FileReadLong",
    "FileReadNumber",
    "FileReadDatetime",
    "FileReadArray",
    "FileReadStruct",
    "FileWriteString",
    "FileWriteInteger",
    "FileWriteDouble",
    "FileWriteFloat",
    "FileWriteLong",
    "FileWriteNumber",
    "FileWriteDatetime",
    "FileWriteArray",
    "FileWriteStruct",
    "FileSeek",
    "FileTell",
    "FileSize",
    "FileFlush",
    "FileDelete",
    "FileMove",
    "FileCopy",
    "FileIsExist",
    "FileFindFirst",
    "FileFindNext",
    "FileFindClose",
    "FolderCreate",
    "FolderDelete",
    "FolderClean",
    "FolderScan",
    "FileSelectDialog",
];

const NETWORK_FUNCTIONS: &[&str] = &[
    "WebRequest",
    "SendFTP",
    "SocketCreate",
    "SocketClose",
    "SocketConnect",
    "SocketIsConnected",
    "SocketIsWritable",
    "SocketIsReadable",
    "SocketRead",
    "SocketReadString",
    "SocketSend",
    "SocketTimeouts",
    "SocketTlsCertificate",
    "SocketTlsHandshake",
    "SocketTlsRead",
    "SocketTlsWrite",
    "SocketTlsReadAvailable",
    "SocketTlsGetPeerCertificate",
    "WebSocketCreate",
    "WebSocketConnect",
    "WebSocketSend",
    "WebSocketRead",
    "WebSocketClose",
];

// `PlaySound`, `SendMail` and `SendNotification` keep their existing runtime-unsupported handling
// so indicators with alert branches still compile and run their chart logic.
const BLOCKING_FUNCTIONS: &[&str] = &[
    "Sleep",
    "MessageBox",
    "MessageBoxA",
    "MessageBoxW",
    "TerminalClose",
    "ShellExecuteW",
    "ShellExecuteA",
    "SendMessage",
    "ShowWindow",
    "MessageBeep",
    "GetClipboard",
    "SetClipboard",
];

const TRADING_FUNCTIONS: &[&str] = &[
    "AccountInfoDouble",
    "AccountInfoInteger",
    "AccountInfoString",
    "AccountNumber",
    "AccountCurrency",
    "AccountLeverage",
    "AccountCompany",
    "AccountName",
    "AccountTradeAllowed",
    "AccountMargin",
    "AccountFreeMargin",
    "AccountEquity",
    "AccountBalance",
    "AccountProfit",
    "AccountServer",
    "PositionsTotal",
    "PositionSelect",
    "PositionSelectByTicket",
    "PositionGetTicket",
    "PositionGetDouble",
    "PositionGetInteger",
    "PositionGetString",
    "PositionClose",
    "PositionCloseBy",
    "PositionClosePartial",
    "PositionModify",
    "OrdersTotal",
    "OrderSelect",
    "OrderGetTicket",
    "OrderGetDouble",
    "OrderGetInteger",
    "OrderGetString",
    "OrderSend",
    "OrderCheck",
    "OrderClose",
    "OrderCloseBy",
    "OrderModify",
    "OrderDelete",
    "HistorySelect",
    "HistorySelectByPosition",
    "HistoryOrdersTotal",
    "HistoryOrderSelect",
    "HistoryOrderGetTicket",
    "HistoryOrderGetDouble",
    "HistoryOrderGetInteger",
    "HistoryOrderGetString",
    "HistoryDealsTotal",
    "HistoryDealSelect",
    "HistoryDealGetTicket",
    "HistoryDealGetDouble",
    "HistoryDealGetInteger",
    "HistoryDealGetString",
    "HistoryPositionsTotal",
    "HistoryPositionSelect",
    "HistoryPositionGetTicket",
    "HistoryPositionGetDouble",
    "HistoryPositionGetInteger",
    "HistoryPositionGetString",
    "OrdersHistoryTotal",
];

pub fn function_refusal(name: &str) -> Option<Refusal> {
    if FILE_FUNCTIONS.contains(&name) {
        return Some(Refusal::File);
    }
    if NETWORK_FUNCTIONS.contains(&name) {
        return Some(Refusal::Network);
    }
    if BLOCKING_FUNCTIONS.contains(&name) {
        return Some(Refusal::Blocking);
    }
    if TRADING_FUNCTIONS.contains(&name) {
        return Some(Refusal::Trading);
    }
    None
}

pub fn function_names() -> impl Iterator<Item = &'static str> {
    FILE_FUNCTIONS
        .iter()
        .chain(NETWORK_FUNCTIONS)
        .chain(BLOCKING_FUNCTIONS)
        .chain(TRADING_FUNCTIONS)
        .copied()
}

/// Measured integer constants used alongside refused functions (see
/// `oracle/measurements/refusal_constants.txt`). Recognising them keeps type checking focused on
/// the refused call instead of also reporting an undeclared identifier for an argument constant.
pub const CONSTANTS: &[(&str, i128)] = &[
    // File flags (MetaTrader 5 build 6416, 2026-12-25).
    ("FILE_READ", 1),
    ("FILE_WRITE", 2),
    ("FILE_BIN", 4),
    ("FILE_CSV", 8),
    ("FILE_TXT", 16),
    ("FILE_ANSI", 32),
    ("FILE_UNICODE", 64),
    ("FILE_SHARE_READ", 128),
    ("FILE_SHARE_WRITE", 256),
    ("FILE_COMMON", 4096),
    ("FILE_END", 7),
    ("FILE_IS_COMMON", 9),
    ("FILE_IS_TEXT", 10),
    ("FILE_IS_BINARY", 11),
    ("FILE_IS_CSV", 12),
    ("FILE_IS_ANSI", 13),
    // Account properties.
    ("ACCOUNT_LOGIN", 0),
    ("ACCOUNT_SERVER", 3),
    ("ACCOUNT_TRADE_ALLOWED", 33),
    ("ACCOUNT_TRADE_EXPERT", 34),
    ("ACCOUNT_LEVERAGE", 35),
    ("ACCOUNT_CURRENCY", 36),
    ("ACCOUNT_BALANCE", 37),
    ("ACCOUNT_CREDIT", 38),
    ("ACCOUNT_PROFIT", 39),
    ("ACCOUNT_EQUITY", 40),
    ("ACCOUNT_MARGIN", 41),
    ("ACCOUNT_MARGIN_FREE", 42),
    ("ACCOUNT_MARGIN_LEVEL", 43),
    // Position properties and types.
    ("POSITION_SYMBOL", 0),
    ("POSITION_TIME", 1),
    ("POSITION_TYPE", 2),
    ("POSITION_VOLUME", 3),
    ("POSITION_PRICE_OPEN", 4),
    ("POSITION_PRICE_CURRENT", 5),
    ("POSITION_SL", 6),
    ("POSITION_TP", 7),
    ("POSITION_COMMISSION", 8),
    ("POSITION_SWAP", 9),
    ("POSITION_PROFIT", 10),
    ("POSITION_COMMENT", 11),
    ("POSITION_MAGIC", 12),
    ("POSITION_IDENTIFIER", 13),
    ("POSITION_TIME_MSC", 14),
    ("POSITION_TIME_UPDATE", 15),
    ("POSITION_TIME_UPDATE_MSC", 16),
    ("POSITION_TICKET", 17),
    ("POSITION_REASON", 18),
    ("POSITION_TYPE_BUY", 0),
    ("POSITION_TYPE_SELL", 1),
    // Deal properties, entries and types.
    ("DEAL_SYMBOL", 0),
    ("DEAL_ORDER", 1),
    ("DEAL_TIME", 2),
    ("DEAL_TYPE", 3),
    ("DEAL_ENTRY", 4),
    ("DEAL_VOLUME", 5),
    ("DEAL_PRICE", 6),
    ("DEAL_COMMISSION", 7),
    ("DEAL_SWAP", 8),
    ("DEAL_PROFIT", 9),
    ("DEAL_COMMENT", 10),
    ("DEAL_MAGIC", 11),
    ("DEAL_POSITION_ID", 12),
    ("DEAL_TICKET", 15),
    ("DEAL_REASON", 16),
    ("DEAL_FEE", 17),
    ("DEAL_ENTRY_IN", 0),
    ("DEAL_ENTRY_OUT", 1),
    ("DEAL_ENTRY_INOUT", 2),
    ("DEAL_ENTRY_OUT_BY", 3),
    ("DEAL_TYPE_BUY", 0),
    ("DEAL_TYPE_SELL", 1),
    // Symbol trade properties.
    ("SYMBOL_TRADE_TICK_VALUE", 26),
    ("SYMBOL_TRADE_STOPS_LEVEL", 31),
    ("SYMBOL_TRADE_FREEZE_LEVEL", 32),
];
