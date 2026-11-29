'use strict';

/*
 * The static-server plumbing of `scripts/web-flip-evidence.cjs`, kept in its own
 * module so every code file stays under the 500-line bound.
 */

const http = require('node:http');

const { CANVAS_ID } = require('./config.cjs');

function httpGet(url, timeout) {
  return new Promise((resolve, reject) => {
    const request = http.get(url, { timeout }, response => {
      if (response.statusCode !== 200) {
        response.resume();
        reject(new Error(`GET ${url} -> ${response.statusCode}`));
        return;
      }
      let body = '';
      response.setEncoding('utf8');
      response.on('data', chunk => {
        body += chunk;
      });
      response.on('end', () => resolve(body));
    });
    request.on('error', reject);
  });
}

async function waitForServer(url, child, timeout, log) {
  const deadline = Date.now() + timeout;
  let lastError = 'no attempt was made';
  while (Date.now() < deadline) {
    if (child.exitCode !== null) {
      throw new Error(
        `the static server exited with code ${child.exitCode} before answering ${url}\n` +
          log.slice(-20).join(''),
      );
    }
    try {
      const body = await httpGet(url, 2000);
      if (body.includes(CANVAS_ID)) return;
      lastError = 'the served page is not the evidence harness';
    } catch (error) {
      lastError = error.message;
    }
    await new Promise(resolve => setTimeout(resolve, 150));
  }
  throw new Error(`the static server never became ready at ${url}: ${lastError}`);
}

async function stopServer(child) {
  if (child === null || child.exitCode !== null) return;
  child.kill('SIGTERM');
  await new Promise(resolve => child.once('exit', resolve));
}

module.exports = { httpGet, waitForServer, stopServer };
