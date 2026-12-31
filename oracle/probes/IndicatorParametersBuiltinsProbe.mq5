// Original MT5 oracle script: IndicatorParameters results for every built-in handle.
int g_file = INVALID_HANDLE;

void W(const string key, const string value)
{
   if(g_file != INVALID_HANDLE)
      FileWriteString(g_file, key + "=" + value + "\r\n");
}

void Dump(const string key, const int handle)
{
   ENUM_INDICATOR type = (ENUM_INDICATOR)12345;
   MqlParam params[];
   ResetLastError();
   int n = IndicatorParameters(handle, type, params);
   int e = GetLastError();
   W(key + ".head",
     "h=" + IntegerToString(handle) + ",n=" + IntegerToString(n) + ",e=" + IntegerToString(e) +
     ",t=" + IntegerToString((int)type) + ",sz=" + ArraySize(params));
   for(int i = 0; i < ArraySize(params); i++)
   {
      W(key + ".p." + IntegerToString(i),
        "t=" + IntegerToString((int)params[i].type) +
        ",i=" + IntegerToString(params[i].integer_value) +
        ",d=" + DoubleToString(params[i].double_value, 8) +
        ",s=" + params[i].string_value);
   }
}

void OnStart()
{
   g_file = FileOpen("indicator_parameters_builtins_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;

   { int h = iMA(_Symbol, _Period, 14, 2, MODE_EMA, PRICE_TYPICAL); Dump("ma", h); }
   { int h = iRSI(_Symbol, _Period, 9, PRICE_MEDIAN); Dump("rsi", h); }
   { int h = iATR(_Symbol, _Period, 7); Dump("atr", h); }
   { int h = iMACD(_Symbol, _Period, 5, 13, 4, PRICE_WEIGHTED); Dump("macd", h); }
   { int h = iBands(_Symbol, _Period, 20, 3, 1.75, PRICE_OPEN); Dump("bands", h); }
   { int h = iStochastic(_Symbol, _Period, 5, 3, 2, MODE_EMA, STO_LOWHIGH); Dump("stochastic", h); }
   { int h = iADX(_Symbol, _Period, 11); Dump("adx", h); }
   { int h = iWPR(_Symbol, _Period, 8); Dump("wpr", h); }
   { int h = iDeMarker(_Symbol, _Period, 6); Dump("demarker", h); }
   { int h = iCCI(_Symbol, _Period, 10, PRICE_LOW); Dump("cci", h); }
   { int h = iStdDev(_Symbol, _Period, 15, 1, MODE_SMMA, PRICE_HIGH); Dump("stddev", h); }
   { int h = iMomentum(_Symbol, _Period, 12, PRICE_CLOSE); Dump("momentum", h); }
   { int h = iOBV(_Symbol, _Period, VOLUME_REAL); Dump("obv", h); }
   { int h = iVolumes(_Symbol, _Period, VOLUME_REAL); Dump("volumes", h); }
   { int h = iSAR(_Symbol, _Period, 0.03, 0.25); Dump("sar", h); }
   { int h = iEnvelopes(_Symbol, _Period, 16, 1, MODE_SMA, PRICE_CLOSE, 0.25); Dump("envelopes", h); }
   { int h = iRVI(_Symbol, _Period, 9); Dump("rvi", h); }
   { int h = iMFI(_Symbol, _Period, 13, VOLUME_TICK); Dump("mfi", h); }
   { int h = iFractals(_Symbol, _Period); Dump("fractals", h); }
   { int h = iAlligator(_Symbol, _Period, 14, 7, 9, 6, 6, 2, MODE_EMA, PRICE_TYPICAL); Dump("alligator", h); }
   { int h = iAO(_Symbol, _Period); Dump("ao", h); }
   { int h = iAC(_Symbol, _Period); Dump("ac", h); }
   { int h = iGator(_Symbol, _Period, 14, 7, 9, 6, 6, 2, MODE_EMA, PRICE_TYPICAL); Dump("gator", h); }
   { int h = iBWMFI(_Symbol, _Period, VOLUME_REAL); Dump("bwmfi", h); }
   { int h = iIchimoku(_Symbol, _Period, 8, 21, 44); Dump("ichimoku", h); }
   { int h = iOsMA(_Symbol, _Period, 6, 14, 5, PRICE_TYPICAL); Dump("osma", h); }
   { int h = iForce(_Symbol, _Period, 10, MODE_LWMA, VOLUME_REAL); Dump("force", h); }
   { int h = iAD(_Symbol, _Period, VOLUME_REAL); Dump("ad", h); }
   { int h = iBearsPower(_Symbol, _Period, 12); Dump("bearspower", h); }
   { int h = iBullsPower(_Symbol, _Period, 12); Dump("bullspower", h); }
   { int h = iChaikin(_Symbol, _Period, 4, 11, MODE_EMA, VOLUME_REAL); Dump("chaikin", h); }
   { int h = iVIDyA(_Symbol, _Period, 8, 11, PRICE_TYPICAL, VOLUME_REAL); Dump("vidya", h); }
   W("done", "1");
   FileClose(g_file);
}
