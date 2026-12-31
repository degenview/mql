// Original MT5 oracle probe: PLOT_SHOW_LABELS is not a declared constant.
#property indicator_chart_window
int f() { return PLOT_SHOW_LABELS; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
   return rates_total;
}
