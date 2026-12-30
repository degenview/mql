// Original MT5 oracle probe: short custom-symbol history for additional built-in handles.
int g_meta = INVALID_HANDLE;
void Meta(const string key, const string value)
{
   if(g_meta != INVALID_HANDLE)
   {
      FileWriteString(g_meta, key + "=" + value + "\r\n");
      FileFlush(g_meta);
   }
}
int GetBuf(const int handle, const int buffer, const int start, const int count, double &out[])
{
   int n = 0;
   for(int tries = 0; tries < 30; tries++)
   {
      n = CopyBuffer(handle, buffer, start, count, out);
      if(n == count || n < 0) break;
      Sleep(100);
   }
   return n;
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
   return updated > 0;
}
double At(const double &a[], const int i)
{
   return i < ArraySize(a) ? a[i] : 0.0;
}
void Dump(const string symbol, const string file)
{
   const int count = 60;
   string p = symbol;
   int h_env = iEnvelopes(p, PERIOD_H1, 14, 0, MODE_SMA, PRICE_CLOSE, 0.1);
   int h_rvi = iRVI(p, PERIOD_H1, 10);
   int h_mfi = iMFI(p, PERIOD_H1, 14, VOLUME_TICK);
   int h_fr = iFractals(p, PERIOD_H1);
   int h_al = iAlligator(p, PERIOD_H1, 13, 8, 8, 5, 5, 3, MODE_SMMA, PRICE_MEDIAN);
   int h_ao = iAO(p, PERIOD_H1);
   int h_ac = iAC(p, PERIOD_H1);
   int h_ga = iGator(p, PERIOD_H1, 13, 8, 8, 5, 5, 3, MODE_SMMA, PRICE_MEDIAN);
   int h_bw = iBWMFI(p, PERIOD_H1, VOLUME_TICK);
   int h_ich = iIchimoku(p, PERIOD_H1, 9, 26, 52);
   int h_osma = iOsMA(p, PERIOD_H1, 12, 26, 9, PRICE_CLOSE);
   int h_force = iForce(p, PERIOD_H1, 13, MODE_EMA, VOLUME_TICK);
   int h_ad = iAD(p, PERIOD_H1, VOLUME_TICK);
   int h_bear = iBearsPower(p, PERIOD_H1, 13);
   int h_bull = iBullsPower(p, PERIOD_H1, 13);
   int h_ch = iChaikin(p, PERIOD_H1, 3, 10, MODE_SMA, VOLUME_TICK);
   int h_vid = iVIDyA(p, PERIOD_H1, 9, 12, PRICE_CLOSE, VOLUME_TICK);
   Meta(file + ".handles", IntegerToString(h_env) + "," + IntegerToString(h_rvi) + ","
      + IntegerToString(h_mfi) + "," + IntegerToString(h_fr) + "," + IntegerToString(h_al) + ","
      + IntegerToString(h_ao) + "," + IntegerToString(h_ac) + "," + IntegerToString(h_ga) + ","
      + IntegerToString(h_bw) + "," + IntegerToString(h_ich) + "," + IntegerToString(h_osma) + ","
      + IntegerToString(h_force) + "," + IntegerToString(h_ad) + "," + IntegerToString(h_bear) + ","
      + IntegerToString(h_bull) + "," + IntegerToString(h_ch) + "," + IntegerToString(h_vid));
   MqlRates rates[];
   int nr = CopyRates(p, PERIOD_H1, 0, count, rates);
   double env0[], env1[], rvi0[], rvi1[], mfi[], fr0[], fr1[];
   double al0[], al1[], al2[], ao[], ac[], ga0[], ga1[], ga2[], ga3[], bw[];
   double ich0[], ich1[], ich2[], ich3[], ich4[], ich5[];
   double osma[], force[], ad[], bear[], bull[], ch[], vid[];
   int counts[32];
   counts[0] = GetBuf(h_env, 0, 0, count, env0);
   counts[1] = GetBuf(h_env, 1, 0, count, env1);
   counts[2] = GetBuf(h_rvi, 0, 0, count, rvi0);
   counts[3] = GetBuf(h_rvi, 1, 0, count, rvi1);
   counts[4] = GetBuf(h_mfi, 0, 0, count, mfi);
   counts[5] = GetBuf(h_fr, 0, 0, count, fr0);
   counts[6] = GetBuf(h_fr, 1, 0, count, fr1);
   counts[7] = GetBuf(h_al, 0, 0, count, al0);
   counts[8] = GetBuf(h_al, 1, 0, count, al1);
   counts[9] = GetBuf(h_al, 2, 0, count, al2);
   counts[10] = GetBuf(h_ao, 0, 0, count, ao);
   counts[11] = GetBuf(h_ac, 0, 0, count, ac);
   counts[12] = GetBuf(h_ga, 0, 0, count, ga0);
   counts[13] = GetBuf(h_ga, 1, 0, count, ga1);
   counts[28] = GetBuf(h_ga, 2, 0, count, ga2);
   counts[29] = GetBuf(h_ga, 3, 0, count, ga3);
   counts[14] = GetBuf(h_bw, 0, 0, count, bw);
   counts[15] = GetBuf(h_ich, 0, 0, count, ich0);
   counts[16] = GetBuf(h_ich, 1, 0, count, ich1);
   counts[17] = GetBuf(h_ich, 2, 0, count, ich2);
   counts[18] = GetBuf(h_ich, 3, 0, count, ich3);
   counts[19] = GetBuf(h_ich, 4, 0, count, ich4);
   counts[20] = GetBuf(h_ich, 5, 0, count, ich5);
   counts[21] = GetBuf(h_osma, 0, 0, count, osma);
   counts[22] = GetBuf(h_force, 0, 0, count, force);
   counts[23] = GetBuf(h_ad, 0, 0, count, ad);
   counts[24] = GetBuf(h_bear, 0, 0, count, bear);
   counts[25] = GetBuf(h_bull, 0, 0, count, bull);
   counts[26] = GetBuf(h_ch, 0, 0, count, ch);
   counts[27] = GetBuf(h_vid, 0, 0, count, vid);
   for(int k = 0; k < 30; k++) Meta("count." + IntegerToString(k), IntegerToString(counts[k]));
   string cs2 = "";
   for(int i = 0; i < 30; i++) cs2 += (i > 0 ? "," : "") + IntegerToString(counts[i]);
   Meta(file + ".counts30", IntegerToString(nr) + "," + cs2);
   string cs = "";
   for(int i = 0; i < 28; i++) cs += (i > 0 ? "," : "") + IntegerToString(counts[i]);
   Meta(file + ".counts", IntegerToString(nr) + "," + cs);
   int f = FileOpen(file, FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(f != INVALID_HANDLE)
   {
      for(int i = 0; i < count; i++)
      {
         string line = IntegerToString(rates[i].time) + "," + DoubleToString(rates[i].open, 8) + ","
            + DoubleToString(rates[i].high, 8) + "," + DoubleToString(rates[i].low, 8) + ","
            + DoubleToString(rates[i].close, 8) + "," + IntegerToString(rates[i].tick_volume) + ","
            + IntegerToString(rates[i].real_volume) + "," + IntegerToString(rates[i].spread);
         line += "," + DoubleToString(At(env0, i), 8) + "," + DoubleToString(At(env1, i), 8);
         line += "," + DoubleToString(At(rvi0, i), 8) + "," + DoubleToString(At(rvi1, i), 8);
         line += "," + DoubleToString(At(mfi, i), 8);
         line += "," + DoubleToString(At(fr0, i), 8) + "," + DoubleToString(At(fr1, i), 8);
         line += "," + DoubleToString(At(al0, i), 8) + "," + DoubleToString(At(al1, i), 8) + "," + DoubleToString(At(al2, i), 8);
         line += "," + DoubleToString(At(ao, i), 8) + "," + DoubleToString(At(ac, i), 8);
         line += "," + DoubleToString(At(ga0, i), 8) + "," + DoubleToString(At(ga1, i), 8);
         line += "," + DoubleToString(At(ga2, i), 8) + "," + DoubleToString(At(ga3, i), 8);
         line += "," + DoubleToString(At(bw, i), 8);
         line += "," + DoubleToString(At(ich0, i), 8) + "," + DoubleToString(At(ich1, i), 8) + "," + DoubleToString(At(ich2, i), 8);
         line += "," + DoubleToString(At(ich3, i), 8) + "," + DoubleToString(At(ich4, i), 8) + "," + DoubleToString(At(ich5, i), 8);
         line += "," + DoubleToString(At(osma, i), 8) + "," + DoubleToString(At(force, i), 8)
            + "," + DoubleToString(At(ad, i), 8) + "," + DoubleToString(At(bear, i), 8)
            + "," + DoubleToString(At(bull, i), 8) + "," + DoubleToString(At(ch, i), 8)
            + "," + DoubleToString(At(vid, i), 8);
         FileWriteString(f, line + "\r\n");
      }
      FileClose(f);
   }
   IndicatorRelease(h_env); IndicatorRelease(h_rvi); IndicatorRelease(h_mfi); IndicatorRelease(h_fr);
   IndicatorRelease(h_al); IndicatorRelease(h_ao); IndicatorRelease(h_ac); IndicatorRelease(h_ga);
   IndicatorRelease(h_bw); IndicatorRelease(h_ich); IndicatorRelease(h_osma); IndicatorRelease(h_force);
   IndicatorRelease(h_ad); IndicatorRelease(h_bear); IndicatorRelease(h_bull); IndicatorRelease(h_ch);
   IndicatorRelease(h_vid);
}
void OnStart()
{
   g_meta = FileOpen("more_builtin_probe_meta.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   Meta("started", "1");
   if(MakeCustom("DVMORE60", 60))
   {
      Dump("DVMORE60", "more_builtin_short60.csv");
      SymbolSelect("DVMORE60", false);
      CustomSymbolDelete("DVMORE60");
   }
   Meta("done", "1");
   FileClose(g_meta);
   Print("MORE_BUILTIN_WARMUP_PROBE_DONE");
}
