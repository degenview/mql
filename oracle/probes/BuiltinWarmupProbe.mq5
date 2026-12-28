// Original MT5 oracle probe: deep EURUSD history and short custom-symbol histories for
// built-in indicator warm-up measurement.
int g_meta = INVALID_HANDLE;
void Meta(const string key, const string value)
{
   if(g_meta != INVALID_HANDLE) FileWriteString(g_meta, key + "=" + value + "\r\n");
}
int GetBuf(const int handle, const int buffer, const int start, const int count, double &out[])
{
   int n = 0;
   for(int tries = 0; tries < 150; tries++)
   {
      n = CopyBuffer(handle, buffer, start, count, out);
      if(n == count) break;
      Sleep(100);
   }
   return n;
}
void WriteRow(const int f, const MqlRates &rate, const double &ma_sma[], const double &ma_ema[],
              const double &ma_smma[], const double &ma_lwma[], const double &rsi[], const double &atr[],
              const double &stdv[], const double &mom[], const double &cci[], const double &bands_mid[],
              const double &bands_up[], const double &bands_lo[], const double &macd_main[],
              const double &macd_sig[], const double &stoch_main[], const double &stoch_sig[],
              const double &adx_main[], const double &adx_plus[], const double &adx_minus[],
              const double &obv[], const double &vol[], const double &sar[], const double &wpr[],
              const double &dm[], const int i)
{
   string line = IntegerToString(rate.time) + "," + DoubleToString(rate.open, 8) + ","
      + DoubleToString(rate.high, 8) + "," + DoubleToString(rate.low, 8) + ","
      + DoubleToString(rate.close, 8) + "," + IntegerToString(rate.tick_volume) + ","
      + IntegerToString(rate.real_volume) + "," + IntegerToString(rate.spread);
   line += "," + DoubleToString(ma_sma[i], 8) + "," + DoubleToString(ma_ema[i], 8)
      + "," + DoubleToString(ma_smma[i], 8) + "," + DoubleToString(ma_lwma[i], 8);
   line += "," + DoubleToString(rsi[i], 8) + "," + DoubleToString(atr[i], 8)
      + "," + DoubleToString(stdv[i], 8) + "," + DoubleToString(mom[i], 8)
      + "," + DoubleToString(cci[i], 8);
   line += "," + DoubleToString(bands_mid[i], 8) + "," + DoubleToString(bands_up[i], 8)
      + "," + DoubleToString(bands_lo[i], 8);
   line += "," + DoubleToString(macd_main[i], 8) + "," + DoubleToString(macd_sig[i], 8);
   line += "," + DoubleToString(stoch_main[i], 8) + "," + DoubleToString(stoch_sig[i], 8);
   line += "," + DoubleToString(adx_main[i], 8) + "," + DoubleToString(adx_plus[i], 8)
      + "," + DoubleToString(adx_minus[i], 8);
   line += "," + DoubleToString(obv[i], 8) + "," + DoubleToString(vol[i], 8)
      + "," + DoubleToString(sar[i], 8) + "," + DoubleToString(wpr[i], 8)
      + "," + DoubleToString(dm[i], 8);
   FileWriteString(f, line + "\r\n");
}
void DumpUniverse(const string symbol, const string filename, const int start_pos, const int count)
{
   int h_ma_sma = iMA(symbol, PERIOD_H1, 14, 0, MODE_SMA, PRICE_CLOSE);
   int h_ma_ema = iMA(symbol, PERIOD_H1, 14, 0, MODE_EMA, PRICE_CLOSE);
   int h_ma_smma = iMA(symbol, PERIOD_H1, 14, 0, MODE_SMMA, PRICE_CLOSE);
   int h_ma_lwma = iMA(symbol, PERIOD_H1, 14, 0, MODE_LWMA, PRICE_CLOSE);
   int h_rsi = iRSI(symbol, PERIOD_H1, 14, PRICE_CLOSE);
   int h_atr = iATR(symbol, PERIOD_H1, 14);
   int h_std = iStdDev(symbol, PERIOD_H1, 20, 0, MODE_SMA, PRICE_CLOSE);
   int h_mom = iMomentum(symbol, PERIOD_H1, 14, PRICE_CLOSE);
   int h_cci = iCCI(symbol, PERIOD_H1, 14, PRICE_TYPICAL);
   int h_bands = iBands(symbol, PERIOD_H1, 20, 0, 2.0, PRICE_CLOSE);
   int h_macd = iMACD(symbol, PERIOD_H1, 12, 26, 9, PRICE_CLOSE);
   int h_stoch = iStochastic(symbol, PERIOD_H1, 5, 3, 3, MODE_SMA, 0);
   int h_adx = iADX(symbol, PERIOD_H1, 14);
   int h_wpr = iWPR(symbol, PERIOD_H1, 14);
   int h_dm = iDeMarker(symbol, PERIOD_H1, 14);
   int h_obv = iOBV(symbol, PERIOD_H1, 0);
   int h_vol = iVolumes(symbol, PERIOD_H1, 0);
   int h_sar = iSAR(symbol, PERIOD_H1, 0.02, 0.2);
   Meta("dump." + filename + ".handles", IntegerToString(h_ma_sma) + "," + IntegerToString(h_ma_ema)
      + "," + IntegerToString(h_rsi) + "," + IntegerToString(h_macd) + "," + IntegerToString(h_sar));
   MqlRates rates[];
   int nr = CopyRates(symbol, PERIOD_H1, start_pos, count, rates);
   double ma_sma[], ma_ema[], ma_smma[], ma_lwma[], rsi[], atr[], stdv[], mom[], cci[], bands_mid[], bands_up[], bands_lo[];
   double macd_main[], macd_sig[], stoch_main[], stoch_sig[], adx_main[], adx_plus[], adx_minus[], wpr[], dm[], obv[], vol[], sar[];
   int n_ma_sma = GetBuf(h_ma_sma, 0, start_pos, count, ma_sma);
   int n_ma_ema = GetBuf(h_ma_ema, 0, start_pos, count, ma_ema);
   int n_ma_smma = GetBuf(h_ma_smma, 0, start_pos, count, ma_smma);
   int n_ma_lwma = GetBuf(h_ma_lwma, 0, start_pos, count, ma_lwma);
   int n_rsi = GetBuf(h_rsi, 0, start_pos, count, rsi);
   int n_atr = GetBuf(h_atr, 0, start_pos, count, atr);
   int n_std = GetBuf(h_std, 0, start_pos, count, stdv);
   int n_mom = GetBuf(h_mom, 0, start_pos, count, mom);
   int n_cci = GetBuf(h_cci, 0, start_pos, count, cci);
   int n_bands = GetBuf(h_bands, 0, start_pos, count, bands_mid) == count
      && GetBuf(h_bands, 1, start_pos, count, bands_up) == count
      && GetBuf(h_bands, 2, start_pos, count, bands_lo) == count ? count : 0;
   int n_macd = GetBuf(h_macd, 0, start_pos, count, macd_main) == count
      && GetBuf(h_macd, 1, start_pos, count, macd_sig) == count ? count : 0;
   int n_stoch = GetBuf(h_stoch, 0, start_pos, count, stoch_main) == count
      && GetBuf(h_stoch, 1, start_pos, count, stoch_sig) == count ? count : 0;
   int n_adx = GetBuf(h_adx, 0, start_pos, count, adx_main) == count
      && GetBuf(h_adx, 1, start_pos, count, adx_plus) == count
      && GetBuf(h_adx, 2, start_pos, count, adx_minus) == count ? count : 0;
   int n_wpr = GetBuf(h_wpr, 0, start_pos, count, wpr);
   int n_dm = GetBuf(h_dm, 0, start_pos, count, dm);
   int n_obv = GetBuf(h_obv, 0, start_pos, count, obv);
   int n_vol = GetBuf(h_vol, 0, start_pos, count, vol);
   int n_sar = GetBuf(h_sar, 0, start_pos, count, sar);
   Meta("dump." + filename + ".counts", IntegerToString(nr) + "," + IntegerToString(n_ma_sma) + ","
      + IntegerToString(n_ma_ema) + "," + IntegerToString(n_ma_smma) + "," + IntegerToString(n_ma_lwma)
      + "," + IntegerToString(n_rsi) + "," + IntegerToString(n_atr) + "," + IntegerToString(n_std)
      + "," + IntegerToString(n_mom) + "," + IntegerToString(n_cci) + "," + IntegerToString(n_bands)
      + "," + IntegerToString(n_macd) + "," + IntegerToString(n_stoch) + "," + IntegerToString(n_adx)
      + "," + IntegerToString(n_wpr) + "," + IntegerToString(n_dm) + "," + IntegerToString(n_obv)
      + "," + IntegerToString(n_vol) + "," + IntegerToString(n_sar));
   int f = FileOpen(filename, FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(f != INVALID_HANDLE)
   {
      int n = MathMin(nr, count);
      for(int i = 0; i < n; i++)
         WriteRow(f, rates[i], ma_sma, ma_ema, ma_smma, ma_lwma, rsi, atr, stdv, mom, cci,
                  bands_mid, bands_up, bands_lo, macd_main, macd_sig, stoch_main, stoch_sig,
                  adx_main, adx_plus, adx_minus, obv, vol, sar, wpr, dm, i);
      FileClose(f);
   }
   IndicatorRelease(h_ma_sma); IndicatorRelease(h_ma_ema); IndicatorRelease(h_ma_smma);
   IndicatorRelease(h_ma_lwma); IndicatorRelease(h_rsi); IndicatorRelease(h_atr);
   IndicatorRelease(h_std); IndicatorRelease(h_mom); IndicatorRelease(h_cci);
   IndicatorRelease(h_bands); IndicatorRelease(h_macd); IndicatorRelease(h_stoch);
   IndicatorRelease(h_adx); IndicatorRelease(h_wpr); IndicatorRelease(h_dm);
   IndicatorRelease(h_obv); IndicatorRelease(h_vol); IndicatorRelease(h_sar);
}
bool MakeCustom(const string symbol, const int bars)
{
   CustomSymbolDelete(symbol);
   bool created = CustomSymbolCreate(symbol, "DegenView");
   Meta("custom." + symbol + ".create", created ? "1" : "0");
   if(!created) return false;
   CustomSymbolSetInteger(symbol, SYMBOL_DIGITS, 5);
   CustomSymbolSetDouble(symbol, SYMBOL_POINT, 0.00001);
   CustomSymbolSetDouble(symbol, SYMBOL_TRADE_TICK_SIZE, 0.00001);
   CustomSymbolSetDouble(symbol, SYMBOL_TRADE_CONTRACT_SIZE, 100000.0);
   SymbolSelect(symbol, true);
   MqlRates src[];
   int n = CopyRates("EURUSD", PERIOD_H1, 1, bars, src);
   Meta("custom." + symbol + ".src", IntegerToString(n));
   int updated = CustomRatesUpdate(symbol, src, n);
   Meta("custom." + symbol + ".update", IntegerToString(updated));
   Sleep(1000);
   MqlRates check[];
   int got = CopyRates(symbol, PERIOD_H1, 0, bars, check);
   Meta("custom." + symbol + ".rates", IntegerToString(got) + " first="
      + (got > 0 ? IntegerToString(check[0].time) : "0") + " last="
      + (got > 0 ? IntegerToString(check[got - 1].time) : "0"));
   return updated > 0;
}
void OnStart()
{
   g_meta = FileOpen("warmup_probe_meta.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   Meta("started", "1");
   DumpUniverse("EURUSD", "builtin_deep_eurusd_h1.csv", 1, 600);
   Meta("deep.done", "1");
   if(MakeCustom("DVWARM60", 60))
   {
      DumpUniverse("DVWARM60", "builtin_short60_eurusd_h1.csv", 0, 60);
      SymbolSelect("DVWARM60", false);
      CustomSymbolDelete("DVWARM60");
   }
   Meta("done", "1");
   FileClose(g_meta);
   Print("BUILTIN_WARMUP_PROBE_DONE");
}
