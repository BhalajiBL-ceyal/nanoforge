# Roadmap

NanoForge's public roadmap shows our vision and planned enhancements. This document is subject to change based on community feedback and development priorities.

## Vision

Transform embedded development for Arduino Nano 33 BLE Sense Rev2 with an intuitive, intelligent IDE that makes machine learning on edge devices accessible to developers at all levels.

## Current Status

**Version**: 0.2.0 (Released)

**Status**: Production-Ready with active development

---

## v0.3.0 - Advanced ML (Q2 2025)

### Target: June 2025

**Focus**: Machine learning model management and deployment

#### Features
- [ ] **TensorFlow Lite Import**
  - Import .tflite models from TensorFlow ecosystem
  - Model validation and format checking
  - Automatic code generation for deployment
  - Status: Planning

- [ ] **ONNX Model Support**
  - Support Open Neural Network Exchange format
  - Cross-platform model compatibility
  - Framework-agnostic ML workflows
  - Status: Planning

- [ ] **Advanced Anomaly Detection**
  - Isolation Forest algorithm
  - One-Class SVM implementation
  - Ensemble methods
  - Status: Design phase

- [ ] **3D Gyroscope Visualization**
  - Real-time 3D orientation visualization
  - Quaternion orientation tracking
  - Gesture recognition prep
  - Status: Research

- [ ] **Board Profile Management**
  - Custom board configurations
  - Hardware-specific settings
  - Preset profiles for common boards
  - Status: Planning

#### Technical
- [ ] Comprehensive integration tests
- [ ] Improved documentation for ML workflows
- [ ] Performance optimizations (SIMD)
- [ ] Better error types (custom error enum)

#### Quality
- [ ] Code review: address v0.2.0 findings
- [ ] Test coverage: >70%
- [ ] Documentation: Complete API reference
- [ ] Security audit: Latest dependency audit

**Effort**: ~8-10 weeks

---

## v0.4.0 - Multi-Board Support (Q3 2025)

### Target: September 2025

**Focus**: Expand hardware support and connectivity

#### Features
- [ ] **Additional Board Support**
  - Arduino MKR series
  - Arduino Uno Rev3
  - Arduino Mega Rev3
  - Arduino Portenta H7
  - Status: Research

- [ ] **Wireless Upload**
  - Upload via Bluetooth Low Energy
  - Upload via WiFi (for WiFi-enabled boards)
  - OTA (Over-The-Air) update capability
  - Status: Planning

- [ ] **Plugin System**
  - Load custom plugins from .so/.dll files
  - Plugin marketplace concept
  - Community extensions support
  - Status: Design phase

- [ ] **Cloud Model Management**
  - Integration with cloud model repositories
  - Model versioning and management
  - Collaborative model development
  - Status: Early planning

#### Integrations
- [ ] MLOps tools integration (MLflow, Weights & Biases)
- [ ] Git integration for project version control
- [ ] GitHub Actions integration for CI/CD
- [ ] CloudML integration for training

**Effort**: ~12-14 weeks

---

## v0.5.0 - Ecosystem (Q4 2025)

### Target: December 2025

**Focus**: Community and production readiness

#### Features
- [ ] **Mobile App** (iOS/Android)
  - Real-time monitoring dashboard
  - Remote model management
  - Data visualization on mobile
  - Push notifications for anomalies
  - Status: Concept

- [ ] **Advanced Debugging**
  - Hardware breakpoints
  - Variable inspection
  - Memory profiling
  - Real-time execution tracing
  - Status: Planning

- [ ] **Collaborative Features**
  - Multi-user project workspace
  - Real-time code collaboration
  - Comment and review system
  - Version control integration
  - Status: Planning

- [ ] **Hardware Abstraction Layer (HAL)**
  - Unified API for multiple boards
  - Sensor abstraction
  - Standardized interfaces
  - Status: Design phase

#### Community
- [ ] Snippet gallery/marketplace
- [ ] Example projects repository
- [ ] Video tutorials
- [ ] Beginner course/documentation
- [ ] Community forums

**Effort**: ~16-18 weeks

---

## v1.0.0 - Stable Release (2026)

### Target: Early 2026

**Focus**: Production stability and enterprise readiness

#### Milestones
- [ ] Complete API stability
- [ ] Long-term support (LTS) commitment
- [ ] Enterprise documentation
- [ ] Commercial support options
- [ ] Performance SLA guarantees

#### Major Features
- [ ] Multi-sketch project management
- [ ] Integrated documentation system
- [ ] Enterprise authentication
- [ ] Advanced telemetry
- [ ] Kubernetes integration (optional)

---

## Future Possibilities (Post v1.0)

### Ambitious Ideas
- **Distributed Learning**: Train models across multiple devices
- **Digital Twin**: Simulate hardware locally
- **Edge Analytics**: Real-time analytics pipeline
- **Hardware Design**: Circuit design integration
- **Hardware Manufacturing**: Design-to-production workflow

### Research Areas
- Federated learning for edge devices
- Quantum computing preparation
- Neuromorphic computing support
- Energy-harvesting optimization
- Ultra-low-power deep sleep modes

---

## Known Limitations & Constraints

### Current Limitations (v0.2.0)
- Arduino Nano 33 BLE Sense Rev2 only (by design)
- Baseline statistical models only (expanding in v0.3)
- No wireless upload (planned v0.4)
- Limited board support (expanding in v0.4)
- No plugin system (planned v0.4)

### Technical Constraints
- **Memory**: Limited by device capabilities
- **Model Size**: Constrained by board storage
- **Real-time**: Bounded by serial baud rates
- **Latency**: Inherent in wireless transmission

### Design Decisions
- **Local First**: No mandatory cloud connection
- **Privacy First**: All data stays on device
- **Focused**: Optimized for specific board (not generic)
- **Open Source**: Community-driven development

---

## Community Contributions Welcome

We actively encourage community contributions in these areas:

### High Priority
- [ ] Unit test coverage expansion
- [ ] Documentation improvements
- [ ] Bug fixes and stability
- [ ] Performance optimization
- [ ] Example projects

### Medium Priority
- [ ] Additional board support (with community testing)
- [ ] Language support (localization)
- [ ] UI/UX improvements
- [ ] Advanced visualization

### Nice to Have
- [ ] Plugin examples
- [ ] Integration examples
- [ ] Tutorial videos
- [ ] Case studies

See [CONTRIBUTING.md](CONTRIBUTING.md) for how to contribute.

---

## Release Strategy

### Version Releases
- **Patch** (0.X.Y): Monthly security/bug fixes
- **Minor** (0.X.0): Quarterly feature releases
- **Major** (X.0.0): Annually or at major milestones

### Support Timeline
- **Current Release**: Active support + features
- **Previous Release**: Critical bugfixes only
- **2+ Releases Back**: EOL

### Breaking Changes
- Announced 2 versions in advance
- Migration guide provided
- Deprecation warnings included
- Legacy code supported when possible

---

## Feedback & Voting

### How to Influence Roadmap

1. **GitHub Discussions**: Share ideas and vote
2. **GitHub Issues**: Detailed feature requests
3. **Community Survey**: Annual feature voting
4. **Roadmap Review**: Quarterly public reviews

### Feature Request Process
1. Post in GitHub Discussions
2. Community upvotes/feedback
3. Featured for roadmap consideration
4. Prioritized based on:
   - Community interest
   - Technical feasibility
   - Alignment with vision
   - Development capacity

---

## Success Metrics

We measure success by:

### User Metrics
- Downloads and active users
- Community engagement
- User satisfaction (NPS)
- Time-to-production for users

### Development Metrics
- Issue resolution time
- Feature delivery velocity
- Code quality scores
- Test coverage

### Business Metrics
- Community contributions
- Enterprise adoption (future)
- Ecosystem growth
- Developer satisfaction

---

## Frequently Asked Questions

**Q: When will version X.Y be released?**  
A: Dates are estimates and subject to change based on community feedback and development capacity. Check GitHub Discussions for progress updates.

**Q: Can I request a feature?**  
A: Absolutely! Open an issue or post in GitHub Discussions. Features are prioritized based on community interest and technical feasibility.

**Q: How long is a version supported?**  
A: Current version receives active support. Previous version gets critical security fixes. Older versions are community-maintained.

**Q: Will NanoForge support board X?**  
A: Planned for v0.4.0 with community board support. Your board might be included if you test and provide feedback!

**Q: Is commercial support available?**  
A: Not yet, planned for v1.0.0. Community support is available via GitHub Discussions.

**Q: Can I help with development?**  
A: Yes! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines. Areas needing help are listed above.

---

## Historical Releases

### v0.2.0 (January 2025)
- Edge AI anomaly detection
- Real-time sensor visualization
- CSV data logging
- Model training interface

### v0.1.0 (January 2025)
- Initial release
- Code editor with syntax highlighting
- Arduino CLI integration
- Basic serial monitoring

---

**Last Updated**: 2025-06-20  
**Next Review**: Quarterly  
**Contact**: GitHub Discussions or Issues

---

**Made with ❤️ by the NanoForge Community**
