import Button from 'react-bootstrap/Button';
import ButtonGroup from 'react-bootstrap/ButtonGroup';
import Col from 'react-bootstrap/Col';
import Container from 'react-bootstrap/Container';
import Form from 'react-bootstrap/Form';
import Nav from 'react-bootstrap/Nav';
import NavDropdown from 'react-bootstrap/NavDropdown';
import Navbar from 'react-bootstrap/Navbar';
import React, { useState } from 'react';
import Row from 'react-bootstrap/Row';
import { FaBuildingLock } from 'react-icons/fa6';
import { GiDialPadlock } from 'react-icons/gi';
import { GiPadlock } from 'react-icons/gi';
import { css } from '@emotion/react';

export interface TopBarProps {
  children: ReactNode;
}

export function TopBar({ children }: TopBarProps) {
  return (
    <Navbar bg="dark" data-bs-theme="dark">
      <Container className="certmint-app">
        <Navbar.Brand href="#home">
          <span
            style={{
              color: '#5FAF62',
            }}
          >
            <FaBuildingLock style={{ color: '#85CD74' }} /> CERTMINT
          </span>
        </Navbar.Brand>
        <Navbar.Toggle aria-controls="basic-navbar-nav" />
        <Navbar.Collapse id="basic-navbar-nav">
          <Nav className="me-auto">
            <NavDropdown title="New Certificate" id="basic-nav-dropdown">
              <NavDropdown.Item href="#action/3.1">CA Signed</NavDropdown.Item>
              <NavDropdown.Item href="#action/3.1">
                Self-Signed
              </NavDropdown.Item>
              <NavDropdown.Item href="#action/3.1">
                Certificate Authority
              </NavDropdown.Item>

              <NavDropdown.Divider />
              <NavDropdown.Item href="#action/3.4">
                Separated link
              </NavDropdown.Item>
            </NavDropdown>
            <Nav.Link href="#home">List Certificates</Nav.Link>
          </Nav>
        </Navbar.Collapse>
      </Container>
    </Navbar>
  );
}

export default TopBar;
