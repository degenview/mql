// Original MT5 oracle indicator: second chart-window indicator with the same short name.
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Buf[];
int OnInit()
{
   SetIndexBuffer(0, Buf, INDICATOR_DATA);
   IndicatorSetString(INDICATOR_SHORTNAME, "Named Probe");
   return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[],
                const double &open[], const double &high[], const double &low[],
                const double &close[], const long &tick_volume[], const long &volume[],
                const int &spread[])
{
   return rates_total;
}
