# Standalone static web container for Kora Website (kora-lang.org)
FROM nginx:1.27-alpine

# Remove default nginx config and install custom hardened config
RUN rm -f /etc/nginx/conf.d/default.conf
COPY nginx.conf /etc/nginx/conf.d/default.conf

# Copy only the public static website assets
COPY index.html /usr/share/nginx/html/index.html
COPY assets /usr/share/nginx/html/assets
COPY css /usr/share/nginx/html/css
COPY data /usr/share/nginx/html/data
COPY js /usr/share/nginx/html/js
COPY pages /usr/share/nginx/html/pages

EXPOSE 18420

HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --retries=3 \
    CMD wget -qO- http://127.0.0.1:18420/health || exit 1
