// Original DegenView QA indicator: colored trend line, slow line, crossover arrows and chart objects.
#property indicator_chart_window
#property indicator_buffers 5
#property indicator_plots 4
#property indicator_label1 "Trend"
#property indicator_type1 DRAW_COLOR_LINE
#property indicator_color1 clrDodgerBlue,clrTomato
#property indicator_width1 2
#property indicator_label2 "Baseline"
#property indicator_type2 DRAW_LINE
#property indicator_color2 clrGoldenrod
#property indicator_width2 2
#property indicator_label3 "Buy"
#property indicator_type3 DRAW_ARROW
#property indicator_color3 clrLime
#property indicator_width3 2
#property indicator_label4 "Sell"
#property indicator_type4 DRAW_ARROW
#property indicator_color4 clrRed
#property indicator_width4 2

input int FastPeriod = 8;
input int SlowPeriod = 21;
input int RangeBars = 60;

double FastBuf[];
double FastColor[];
double SlowBuf[];
double BuyBuf[];
double SellBuf[];

class CVisualState
{
public:
    int m_ups;
    CVisualState()
    {
        m_ups = 0;
    }
    void Record(int ups)
    {
        m_ups = ups;
    }
    int Ups() const
    {
        return m_ups;
    }
};

CVisualState g_state;

int OnInit()
{
    SetIndexBuffer(0, FastBuf, INDICATOR_DATA);
    SetIndexBuffer(1, FastColor, INDICATOR_COLOR_INDEX);
    SetIndexBuffer(2, SlowBuf, INDICATOR_DATA);
    SetIndexBuffer(3, BuyBuf, INDICATOR_DATA);
    SetIndexBuffer(4, SellBuf, INDICATOR_DATA);
    PlotIndexSetInteger(2, PLOT_ARROW, 233);
    PlotIndexSetInteger(3, PLOT_ARROW, 234);
    PlotIndexSetDouble(0, PLOT_EMPTY_VALUE, EMPTY_VALUE);
    PlotIndexSetDouble(1, PLOT_EMPTY_VALUE, EMPTY_VALUE);
    PlotIndexSetDouble(2, PLOT_EMPTY_VALUE, EMPTY_VALUE);
    PlotIndexSetDouble(3, PLOT_EMPTY_VALUE, EMPTY_VALUE);
    IndicatorSetString(INDICATOR_SHORTNAME, "VisualSuite");
    return INIT_SUCCEEDED;
}

double SimpleAverage(const double &values[], int end, int period)
{
    double sum = 0.0;
    for(int k = end - period + 1; k <= end; k++)
        sum += values[k];
    return sum / period;
}

void UpdateObjects(const datetime &time[], const double &high[], const double &low[], const double &close[], int rates_total)
{
    ObjectsDeleteAll(0, "VS_");
    if(rates_total < 20)
        return;
    int bars = RangeBars;
    if(bars > rates_total)
        bars = rates_total;
    int first = rates_total - bars;
    int last = rates_total - 1;
    int hi_index = first;
    int lo_index = first;
    for(int i = first; i <= last; i++)
    {
        if(high[i] > high[hi_index])
            hi_index = i;
        if(low[i] < low[lo_index])
            lo_index = i;
    }
    double span = high[hi_index] - low[lo_index];
    if(span <= 0.0)
        span = _Point;
    double top = high[hi_index] + span * 0.20;
    double bottom = low[lo_index] - span * 0.20;

    string zone = "VS_Zone";
    ObjectCreate(0, zone, OBJ_RECTANGLE, 0, time[first], top, time[last], bottom);
    ObjectSetInteger(0, zone, OBJPROP_COLOR, clrSlateGray);
    ObjectSetInteger(0, zone, OBJPROP_STYLE, STYLE_DASH);
    ObjectSetInteger(0, zone, OBJPROP_WIDTH, 1);
    ObjectSetInteger(0, zone, OBJPROP_BACK, true);
    ObjectSetString(0, zone, OBJPROP_TEXT, "Range");

    string line = "VS_TrendLine";
    ObjectCreate(0, line, OBJ_TREND, 0, time[first], high[hi_index], time[last], close[last]);
    ObjectSetInteger(0, line, OBJPROP_COLOR, clrGold);
    ObjectSetInteger(0, line, OBJPROP_WIDTH, 2);
    ObjectSetInteger(0, line, OBJPROP_STYLE, STYLE_SOLID);

    string level = "VS_HighLevel";
    ObjectCreate(0, level, OBJ_HLINE, 0, 0, high[hi_index]);
    ObjectSetInteger(0, level, OBJPROP_COLOR, clrMediumOrchid);
    ObjectSetInteger(0, level, OBJPROP_STYLE, STYLE_DOT);
    ObjectSetInteger(0, level, OBJPROP_WIDTH, 1);

    string label = "VS_Label";
    ObjectCreate(0, label, OBJ_TEXT, 0, time[hi_index], top);
    ObjectSetString(0, label, OBJPROP_TEXT, "QA high");
    ObjectSetInteger(0, label, OBJPROP_COLOR, clrAqua);

    string low_label = "VS_LowLabel";
    ObjectCreate(0, low_label, OBJ_TEXT, 0, time[lo_index], bottom);
    ObjectSetString(0, low_label, OBJPROP_TEXT, "QA low");
    ObjectSetInteger(0, low_label, OBJPROP_COLOR, clrSalmon);
}

int OnCalculate(const int rates_total,
                const int prev_calculated,
                const datetime &time[],
                const double &open[],
                const double &high[],
                const double &low[],
                const double &close[],
                const long &tick_volume[],
                const long &volume[],
                const int &spread[])
{
    if(rates_total <= 0)
        return 0;
    int warmup = SlowPeriod;
    if(FastPeriod > warmup)
        warmup = FastPeriod;
    double prev_fast = 0.0;
    double prev_slow = 0.0;
    bool have_prev = false;
    int ups = 0;
    for(int i = 0; i < rates_total; i++)
    {
        FastBuf[i] = EMPTY_VALUE;
        FastColor[i] = 0.0;
        SlowBuf[i] = EMPTY_VALUE;
        BuyBuf[i] = EMPTY_VALUE;
        SellBuf[i] = EMPTY_VALUE;
        if(i < warmup - 1)
            continue;
        double fast = SimpleAverage(close, i, FastPeriod);
        double slow = SimpleAverage(close, i, SlowPeriod);
        FastBuf[i] = fast;
        SlowBuf[i] = slow;
        FastColor[i] = (fast >= slow) ? 0.0 : 1.0;
        if(have_prev)
        {
            if(prev_fast <= prev_slow && fast > slow)
            {
                BuyBuf[i] = low[i] - 12.0 * _Point;
                ups++;
            }
            if(prev_fast >= prev_slow && fast < slow)
                SellBuf[i] = high[i] + 12.0 * _Point;
        }
        prev_fast = fast;
        prev_slow = slow;
        have_prev = true;
    }
    g_state.Record(ups);
    UpdateObjects(time, high, low, close, rates_total);
    return rates_total;
}
