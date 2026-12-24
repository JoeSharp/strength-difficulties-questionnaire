export const BASE_REPORTING_PERIOD_URL = "/api/reportingPeriod";

export type ReportingPeriod = {
  clientId: string;
  periodId: string;
  period: string;
};
