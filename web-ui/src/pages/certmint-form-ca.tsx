import React, { useState } from 'react';
import Container from 'react-bootstrap/Container';
import Nav from 'react-bootstrap/Nav';
import Navbar from 'react-bootstrap/Navbar';
import NavDropdown from 'react-bootstrap/NavDropdown';
import Button from 'react-bootstrap/Button';
import Form from 'react-bootstrap/Form';
import Row from 'react-bootstrap/Row';
import Col from 'react-bootstrap/Col';
import Field from '../components/field';
import TopBar from '../components/topbar';
import EnableAbleField from '../components/enableable-form-field';
import CheckboxField from '../components/checkbox';
import { css } from '@emotion/react';
import ButtonGroup from 'react-bootstrap/ButtonGroup';
import { GiPadlock } from 'react-icons/gi';
import { GiDialPadlock } from 'react-icons/gi';
import { FaBuildingLock } from 'react-icons/fa6';
import { render } from '../render';

export function CertmintFormCertificateAuthority() {
  const [expireAtValue, setExpireAtValue] = useState();
  const notAfterDaysPlaceholder = 5840;
  const expireAtPlaceholder = new Date(
    new Date().getTime() + 60 * 60 * 24 * 365 * notAfterDaysPlaceholder,
  );
  // export function CertmintFormCertificateAuthority({children}: CertmintFormCertificateAuthorityProps) {
  return (
    <>
      <TopBar />
      <Container className="certmint-app">
        <Form className="certname-form">
          <Row>
            <Col md="3">
              <Field
                id={'domain'}
                label="domain"
                placeholder=".e.g.: domain.com"
              />
            </Col>
            <Col md="3">
              <EnableAbleField
                id="common-name"
                label="common name"
                placeholder=".e.g.: Domain Inc"
              />
            </Col>
            <Col md="3">
              <EnableAbleField
                id="country-code"
                label="country code"
                placeholder=".e.g.: US"
              />
            </Col>
          </Row>
          <Row>
            <Col md="6">
              <EnableAbleField
                id="serial-number"
                label="serial number"
                placeholder="00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF"
              />
            </Col>
            <Col md="3">
              <EnableAbleField
                id="state-name"
                label="state or province name"
                placeholder=".e.g.: California"
              />
            </Col>
          </Row>
          <Row>
            <Col md="3">
              <EnableAbleField
                id="not-after-days"
                label="Not After (Days)"
                placeholder={notAfterDaysPlaceholder}
              />
            </Col>
            <Col md="6">
              <EnableAbleField
                id="expire-at-date"
                label="Expire At (Date)"
                placeholder={expireAtPlaceholder}
              />
            </Col>
          </Row>
          <Row>
            <Col md="3">
              <CheckboxField id="ca" label="Is Certificate Authority?" />
              <CheckboxField id="self-signed" label="Self-signed?" />
              <CheckboxField id="ca-signed" label="CA-signed?" />
            </Col>
            <Col md="3">
              <EnableAbleField
                id="issuer-keypair"
                label="issuer keypair"
                type="file"
                placeholder=""
              />
            </Col>
            <Col md="3">
              <EnableAbleField
                id="issuer-pemfile"
                label="issuer pemfile"
                type="file"
                placeholder=""
              />
            </Col>
          </Row>

          <Row>
            <Col>
              <center>
                <ButtonGroup aria-label="Basic example">
                  <Button variant="success" type="submit">
                    Generate Certificate
                  </Button>
                  <Button variant="info">Close</Button>
                </ButtonGroup>
              </center>
            </Col>
          </Row>
        </Form>
      </Container>
    </>
  );
}
render('root', CertmintFormCertificateAuthority, {});

export default CertmintFormCertificateAuthority;
// domain_name: rootca.google.com
// alt_name_ip: []
// alt_name_dns: []
// alt_name_uri: []
// alt_name_rfc822: []
// is_ca: true
// no_ca: false
// self_signed: true
// organization_name: Google Inc
// common_name: Google
// country_name: US
// locality_name: New York
// state_or_province_name: New York
// organizational_unit_name: null
// server_auth: true
// client_auth: false
// key_identifier_method_pre_specified: []
// not_after_days: 3654
// expire_at: null
// serial_number: null
// use_authority_key_identifier_extension: false
// ca_constrained_to_intermediate: null
