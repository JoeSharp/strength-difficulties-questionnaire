import type { Assessor, DemographicFilter } from "../types";
import type { ReportingPeriod } from "../ReportingPeriodApi/reportingPeriodApi";

export const BASE_SDQ_URL = "/api/sdq";

export type SdqScore = {
  statement: string;
  score: number;
};

export type SdqSubmission = {
  clientId: string;
  period: number;
  assessor: Assessor;
  scores: SdqScore[];
};

export type SdqReportingPeriod = {
  period: ReportingPeriod;
  responses: Record<Assessor, SdqSubmission[]>;
};

export type SdqSubmissionSummary = {
  clientId: string;
  assessor: Assessor;
  period: string;
  categorySubTotals: Record<string, number>;
  postureSubTotals: Record<string, number>;
  totalDifficulties: number;
};

export type SdqSubmissionSummaryByPeriod = Record<
  string,
  SdqSubmissionSummary[]
>;

export type SdqSubmissionSummaryByClient = Record<
  string,
  SdqSubmissionSummaryByPeriod
>;

export type Progress = {
  last: number;
  first: number;
  delta: number;
};

export type SdqProgressSummary = {
  clientId: string;
  assessor: Assessor;
  categoryProgress: Record<string, Progress>;
  postureProgress: Record<string, Progress>;
  totalDifficulties: Progress;
};

export type SdqProgressSummaryByClient = Record<string, SdqProgressSummary[]>;

export type SdqQueryDTO = {
  assessors: Assessor[];
  filters: DemographicFilter[];
  from: string;
  to: string;
};
