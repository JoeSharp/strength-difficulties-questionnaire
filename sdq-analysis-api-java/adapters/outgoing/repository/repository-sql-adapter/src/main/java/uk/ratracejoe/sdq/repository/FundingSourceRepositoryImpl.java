package uk.ratracejoe.sdq.repository;

import java.util.List;
import java.util.Optional;
import java.util.UUID;
import lombok.RequiredArgsConstructor;
import org.springframework.jdbc.core.simple.JdbcClient;
import uk.ratracejoe.sdq.model.demographics.FundingSource;

@RequiredArgsConstructor
public class FundingSourceRepositoryImpl {
  private final JdbcClient jdbcClient;

  public void save(UUID clientId, List<FundingSource> fundingSources) {
    jdbcClient
        .sql("DELETE FROM funding_source WHERE client_id=:clientId")
        .param("clientId", clientId)
        .update();
    Optional.ofNullable(fundingSources)
        .orElseGet(List::of)
        .forEach(
            source ->
                jdbcClient
                    .sql(
                        "INSERT INTO funding_source (client_id, funding_source) VALUES (:clientId, :fundingSource)")
                    .param("clientId", clientId)
                    .param("fundingSource", source.name())
                    .update());
  }
}
