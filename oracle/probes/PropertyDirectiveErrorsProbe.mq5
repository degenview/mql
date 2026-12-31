// Original MT5 oracle probe: rejected property names and indices.
#property indicator_chart_window
#property indicator_digits 5
#property indicator_shortname "X"
#property indicator_shift1 2
#property foo 1
#property indicator_arrow1 233
#property indicator_bars 2
#property indicator_levels 3
#property indicator_levelvalue 1.5
#property indicator_level0 10
#property indicator_levelabc 10
#property indicator_type DRAW_LINE
#property indicator_color clrRed
#property indicator_label "X"
#property indicator_level 10
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
   return rates_total;
}
