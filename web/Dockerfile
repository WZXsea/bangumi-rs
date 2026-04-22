FROM m.daocloud.io/docker.io/library/node:20-slim AS builder

WORKDIR /app
COPY . .

RUN npm install
RUN npm run build

FROM m.daocloud.io/docker.io/library/nginx:alpine
COPY --from=builder /app/dist /usr/share/nginx/html

EXPOSE 80
CMD ["nginx", "-g", "daemon off;"] 