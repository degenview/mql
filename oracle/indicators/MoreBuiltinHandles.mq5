// Original test indicator: exercise additional Stage 4 built-in indicator handles.
#property indicator_chart_window
#property indicator_buffers 30
#property indicator_plots 30
double B0[];
double B1[];
double B2[];
double B3[];
double B4[];
double B5[];
double B6[];
double B7[];
double B8[];
double B9[];
double B10[];
double B11[];
double B12[];
double B13[];
double B14[];
double B15[];
double B16[];
double B17[];
double B18[];
double B19[];
double B20[];
double B21[];
double B22[];
double B23[];
double B24[];
double B25[];
double B26[];
double B27[];
double B28[];
double B29[];
void CopyInto(const int handle, const int buffer, const int n, double &dst[])
{
   double tmp[];
   int got = CopyBuffer(handle, buffer, 0, n, tmp);
   for(int i = 0; i < n; i++)
      dst[i] = i < got ? tmp[i] : 0.0;
}
int OnInit()
{

   SetIndexBuffer(0, B0, INDICATOR_CALCULATIONS);
   SetIndexBuffer(1, B1, INDICATOR_CALCULATIONS);
   SetIndexBuffer(2, B2, INDICATOR_CALCULATIONS);
   SetIndexBuffer(3, B3, INDICATOR_CALCULATIONS);
   SetIndexBuffer(4, B4, INDICATOR_CALCULATIONS);
   SetIndexBuffer(5, B5, INDICATOR_CALCULATIONS);
   SetIndexBuffer(6, B6, INDICATOR_CALCULATIONS);
   SetIndexBuffer(7, B7, INDICATOR_CALCULATIONS);
   SetIndexBuffer(8, B8, INDICATOR_CALCULATIONS);
   SetIndexBuffer(9, B9, INDICATOR_CALCULATIONS);
   SetIndexBuffer(10, B10, INDICATOR_CALCULATIONS);
   SetIndexBuffer(11, B11, INDICATOR_CALCULATIONS);
   SetIndexBuffer(12, B12, INDICATOR_CALCULATIONS);
   SetIndexBuffer(13, B13, INDICATOR_CALCULATIONS);
   SetIndexBuffer(14, B14, INDICATOR_CALCULATIONS);
   SetIndexBuffer(15, B15, INDICATOR_CALCULATIONS);
   SetIndexBuffer(16, B16, INDICATOR_CALCULATIONS);
   SetIndexBuffer(17, B17, INDICATOR_CALCULATIONS);
   SetIndexBuffer(18, B18, INDICATOR_CALCULATIONS);
   SetIndexBuffer(19, B19, INDICATOR_CALCULATIONS);
   SetIndexBuffer(20, B20, INDICATOR_CALCULATIONS);
   SetIndexBuffer(21, B21, INDICATOR_CALCULATIONS);
   SetIndexBuffer(22, B22, INDICATOR_CALCULATIONS);
   SetIndexBuffer(23, B23, INDICATOR_CALCULATIONS);
   SetIndexBuffer(24, B24, INDICATOR_CALCULATIONS);
   SetIndexBuffer(25, B25, INDICATOR_CALCULATIONS);
   SetIndexBuffer(26, B26, INDICATOR_CALCULATIONS);
   SetIndexBuffer(27, B27, INDICATOR_CALCULATIONS);
   SetIndexBuffer(28, B28, INDICATOR_CALCULATIONS);
   SetIndexBuffer(29, B29, INDICATOR_CALCULATIONS);
   return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{

   int h_env = iEnvelopes(_Symbol, _Period, 14, 0, MODE_SMA, PRICE_CLOSE, 0.1);
   CopyInto(h_env, 0, rates_total, B0);
   CopyInto(h_env, 1, rates_total, B1);
   int h_rvi = iRVI(_Symbol, _Period, 10);
   CopyInto(h_rvi, 0, rates_total, B2);
   CopyInto(h_rvi, 1, rates_total, B3);
   int h_mfi = iMFI(_Symbol, _Period, 14, VOLUME_TICK);
   CopyInto(h_mfi, 0, rates_total, B4);
   int h_fr = iFractals(_Symbol, _Period);
   CopyInto(h_fr, 0, rates_total, B5);
   CopyInto(h_fr, 1, rates_total, B6);
   int h_al = iAlligator(_Symbol, _Period, 13, 8, 8, 5, 5, 3, MODE_SMMA, PRICE_MEDIAN);
   CopyInto(h_al, 0, rates_total, B7);
   CopyInto(h_al, 1, rates_total, B8);
   CopyInto(h_al, 2, rates_total, B9);
   int h_ao = iAO(_Symbol, _Period);
   CopyInto(h_ao, 0, rates_total, B10);
   int h_ac = iAC(_Symbol, _Period);
   CopyInto(h_ac, 0, rates_total, B11);
   int h_ga = iGator(_Symbol, _Period, 13, 8, 8, 5, 5, 3, MODE_SMMA, PRICE_MEDIAN);
   CopyInto(h_ga, 0, rates_total, B12);
   CopyInto(h_ga, 1, rates_total, B13);
   CopyInto(h_ga, 2, rates_total, B14);
   CopyInto(h_ga, 3, rates_total, B15);
   int h_bw = iBWMFI(_Symbol, _Period, VOLUME_TICK);
   CopyInto(h_bw, 0, rates_total, B16);
   int h_ich = iIchimoku(_Symbol, _Period, 9, 26, 52);
   CopyInto(h_ich, 0, rates_total, B17);
   CopyInto(h_ich, 1, rates_total, B18);
   CopyInto(h_ich, 2, rates_total, B19);
   CopyInto(h_ich, 3, rates_total, B20);
   CopyInto(h_ich, 4, rates_total, B21);
   CopyInto(h_ich, 5, rates_total, B22);
   int h_osma = iOsMA(_Symbol, _Period, 12, 26, 9, PRICE_CLOSE);
   CopyInto(h_osma, 0, rates_total, B23);
   int h_force = iForce(_Symbol, _Period, 13, MODE_EMA, VOLUME_TICK);
   CopyInto(h_force, 0, rates_total, B24);
   int h_ad = iAD(_Symbol, _Period, VOLUME_TICK);
   CopyInto(h_ad, 0, rates_total, B25);
   int h_bear = iBearsPower(_Symbol, _Period, 13);
   CopyInto(h_bear, 0, rates_total, B26);
   int h_bull = iBullsPower(_Symbol, _Period, 13);
   CopyInto(h_bull, 0, rates_total, B27);
   int h_ch = iChaikin(_Symbol, _Period, 3, 10, MODE_SMA, VOLUME_TICK);
   CopyInto(h_ch, 0, rates_total, B28);
   int h_vid = iVIDyA(_Symbol, _Period, 9, 12, PRICE_CLOSE, VOLUME_TICK);
   CopyInto(h_vid, 0, rates_total, B29);
   return rates_total;
}
