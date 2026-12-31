// Original MT5 oracle indicator: separate-window indicator with an explicit short name.
#property indicator_separate_window
#property indicator_buffers 1
#property indicator_plots 1
double Buf[];
int OnInit()
{
   SetIndexBuffer(0, Buf, INDICATOR_DATA);
   IndicatorSetString(INDICATOR_SHORTNAME, "Separate Probe");
   return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[],
                const double &open[], const double &high[], const double &low[],
                const double &close[], const long &tick_volume[], const long &volume[],
                const int &spread[])
{
   return rates_total;
}
