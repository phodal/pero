FROM scratch
LABEL org.opencontainers.image.source="https://github.com/phodal/pero" \
      org.opencontainers.image.licenses="LicenseRef-MITNC-1.1"
COPY pero-server /pero-server
COPY ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
USER 10001:10001
EXPOSE 8787
ENTRYPOINT ["/pero-server"]
